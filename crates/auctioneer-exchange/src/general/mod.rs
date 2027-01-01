//! Request-scoped General controllers; activation requires qualified host facts.

mod blocking;
pub(crate) mod execution;
mod impression;
mod instances;
mod root;
mod selection;
mod view;

#[cfg(any(test, feature = "test-support"))]
type LayoutRow = (&'static str, usize, usize);

#[cfg(any(test, feature = "test-support"))]
const fn layout<T>(name: &'static str) -> LayoutRow {
    (name, size_of::<T>(), align_of::<T>())
}

/// Compiler layouts only, not additive charges or physical qualification.
/// Inline/nested fields must not be charged again through their separate rows.
/// Lifetime substitutions select types; no owner, instance or value is constructed.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub const fn general_layouts() -> [(&'static str, usize, usize); 34] {
    let [
        driver,
        input,
        projection,
        scoped_bid,
        warning,
        processed,
        receiver,
        selected,
        final_outcome,
        request_backing,
        candidate_backing,
        owned_root,
        owned_banner,
        owned_attributes,
        owned_impression,
        retained,
        blocking_backing,
        root_references,
        disclosure,
    ] = execution::layouts();
    let [instance, instances] = instances::layouts();
    let [
        impression_slot,
        transaction,
        processed_commit,
        receiver_commit,
        processed_request,
        receiver_request,
    ] = blocking::layouts();
    let [root] = root::layouts();
    let [impression] = impression::layouts();
    let [scoped_impression, view_input] = view::layouts();
    let [selection, response, observation] = selection::layouts();
    [
        driver,
        input,
        projection,
        scoped_bid,
        warning,
        processed,
        receiver,
        selected,
        final_outcome,
        request_backing,
        candidate_backing,
        owned_root,
        owned_banner,
        owned_attributes,
        owned_impression,
        retained,
        blocking_backing,
        root_references,
        disclosure,
        instance,
        instances,
        impression_slot,
        transaction,
        processed_commit,
        receiver_commit,
        processed_request,
        receiver_request,
        root,
        impression,
        scoped_impression,
        view_input,
        selection,
        response,
        observation,
    ]
}
