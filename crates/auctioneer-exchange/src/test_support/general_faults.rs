//! Refusal-only General faults scoped to one poll of an explicitly wrapped test future.
//!
//! No rule survives a poll, including Pending or unwinding. Synchronous work
//! reentrantly polled by that future shares its scope; wrap the request future,
//! never an executor or a collection of unrelated requests.

use auctioneer_config_data::modules::GeneralStage;
use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::marker::PhantomData;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Rule {
    stage: GeneralStage,
    receiver: Option<usize>,
}

thread_local! {
    static ACTIVE: Cell<Option<Rule>> = const { Cell::new(None) };
}

struct Restore(Option<Rule>);

impl Drop for Restore {
    fn drop(&mut self) {
        ACTIVE.with(|active| active.set(self.0));
    }
}

struct LocalPoll {
    rule: Rule,
    _local: PhantomData<Rc<()>>,
}

impl LocalPoll {
    fn poll<F: Future>(&self, future: Pin<&mut F>, context: &mut Context<'_>) -> Poll<F::Output> {
        let _restore = Restore(ACTIVE.with(|active| active.replace(Some(self.rule))));
        future.poll(context)
    }
}

/// Poll a single test request under an exact stage/original-receiver refusal.
/// `None` matches only a stage without a receiver, not every receiver. This
/// allocates no storage and grants neither qualification, funding nor access.
/// The returned future is deliberately neither Send nor Sync, even for a Send
/// input future, so a suspended rule wrapper cannot migrate between threads.
pub async fn with_failure<F: Future>(
    stage: GeneralStage,
    receiver: Option<usize>,
    future: F,
) -> F::Output {
    let local = LocalPoll {
        rule: Rule { stage, receiver },
        _local: PhantomData,
    };
    let mut pinned = pin!(future);
    poll_fn(|context| local.poll(pinned.as_mut(), context)).await
}

pub(crate) fn should_refuse(stage: GeneralStage, receiver: Option<usize>) -> bool {
    ACTIVE.with(|active| active.get() == Some(Rule { stage, receiver }))
}

#[cfg(test)]
mod tests {
    use super::{should_refuse, with_failure};
    use auctioneer_config_data::modules::GeneralStage;
    use futures::executor::block_on;
    use std::cell::Cell;
    use std::future::{Future, poll_fn, ready};
    use std::pin::{Pin, pin};
    use std::task::{Context, Poll, Waker};

    const PROCESSED: GeneralStage = GeneralStage::ProcessedAuctionRequest;
    const RAW: GeneralStage = GeneralStage::RawBidderResponse;

    #[test]
    fn rule_is_active_only_inside_each_wrapped_poll() {
        let polls = Cell::new(0_usize);
        let inner = poll_fn(|_context| {
            assert!(should_refuse(RAW, Some(3)));
            assert!(!should_refuse(RAW, None));
            assert!(!should_refuse(RAW, Some(2)));
            polls.set(polls.get().checked_add(1).unwrap());
            if polls.get() == 1 {
                Poll::Pending
            } else {
                Poll::Ready(())
            }
        });
        let mut wrapped = pin!(with_failure(RAW, Some(3), inner));
        let mut context = Context::from_waker(Waker::noop());
        assert!(!should_refuse(RAW, Some(3)));
        assert!(wrapped.as_mut().poll(&mut context).is_pending());
        assert!(!should_refuse(RAW, Some(3)));
        assert!(wrapped.as_mut().poll(&mut context).is_ready());
        assert_eq!(polls.get(), 2);
        assert!(!should_refuse(RAW, Some(3)));
    }

    #[test]
    fn nested_rules_restore_outer_poll_and_then_clear() {
        block_on(with_failure(PROCESSED, None, async {
            assert!(should_refuse(PROCESSED, None));
            with_failure(RAW, Some(3), async {
                assert!(should_refuse(RAW, Some(3)));
                assert!(!should_refuse(PROCESSED, None));
            })
            .await;
            assert!(should_refuse(PROCESSED, None));
            assert!(!should_refuse(RAW, Some(3)));
        }));
        assert!(!should_refuse(PROCESSED, None));
        assert!(!should_refuse(RAW, Some(3)));
    }

    struct PendingDrop<'a>(&'a Cell<bool>);

    impl Future for PendingDrop<'_> {
        type Output = ();
        fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<()> {
            assert!(should_refuse(PROCESSED, None));
            Poll::Pending
        }
    }

    impl Drop for PendingDrop<'_> {
        fn drop(&mut self) {
            assert!(!should_refuse(PROCESSED, None));
            self.0.set(true);
        }
    }

    #[test]
    fn cancellation_before_or_after_poll_drops_without_rule() {
        for poll in [false, true] {
            let dropped = Cell::new(false);
            let mut wrapped = Box::pin(with_failure(PROCESSED, None, PendingDrop(&dropped)));
            if poll {
                let mut context = Context::from_waker(Waker::noop());
                assert!(wrapped.as_mut().poll(&mut context).is_pending());
            }
            assert!(!should_refuse(PROCESSED, None));
            drop(wrapped);
            assert!(dropped.get());
            assert!(!should_refuse(PROCESSED, None));
        }
    }

    #[cfg(panic = "unwind")]
    #[test]
    fn unwinding_restores_outer_rule_and_then_clears() {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        block_on(with_failure(PROCESSED, None, async {
            let mut inner = pin!(with_failure(RAW, Some(3), async {
                assert!(should_refuse(RAW, Some(3)));
                panic!("intentional scoped General fault unwind");
            }));
            let mut context = Context::from_waker(Waker::noop());
            drop(
                catch_unwind(AssertUnwindSafe(|| inner.as_mut().poll(&mut context)))
                    .expect_err("the inner fixture must unwind"),
            );
            assert!(should_refuse(PROCESSED, None));
            assert!(!should_refuse(RAW, Some(3)));
        }));
        assert!(!should_refuse(PROCESSED, None));
        let mut outer = pin!(with_failure(PROCESSED, None, async {
            panic!("intentional outer General fault unwind");
        }));
        let mut context = Context::from_waker(Waker::noop());
        drop(
            catch_unwind(AssertUnwindSafe(|| outer.as_mut().poll(&mut context)))
                .expect_err("the outer fixture must unwind"),
        );
        assert!(!should_refuse(PROCESSED, None));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn active_rule_is_not_visible_on_another_thread() {
        use std::thread;
        block_on(with_failure(PROCESSED, None, async {
            assert!(should_refuse(PROCESSED, None));
            let leaked = thread::spawn(|| should_refuse(PROCESSED, None))
                .join()
                .unwrap();
            assert!(!leaked);
            assert!(should_refuse(PROCESSED, None));
        }));
        assert!(!should_refuse(PROCESSED, None));
    }

    #[test]
    fn wrapper_is_not_send_even_for_a_send_future() {
        trait AmbiguousIfSend<Marker> {
            fn assert_local(&self) {}
        }
        impl<T: ?Sized> AmbiguousIfSend<()> for T {}
        impl<T: ?Sized + Send> AmbiguousIfSend<u8> for T {}
        fn require_send<T: Send>(_value: &T) {}
        let inner = ready(());
        require_send(&inner);
        let wrapped = with_failure(PROCESSED, None, inner);
        // This method is ambiguous if the concrete wrapper ever becomes Send.
        AmbiguousIfSend::assert_local(&wrapped);
        block_on(wrapped);
        assert!(!should_refuse(PROCESSED, None));
    }
}
