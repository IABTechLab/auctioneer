//! Managed-ingress and handler-to-socket disclosure checks using the shipped
//! local bidder, boot envelope, timer and outbound client. Only the runtime
//! config store is a fixture.
//! The sole parent test runs exact-selector children sequentially: managed SDK
//! serving owns a blocking worker that only the child process can hard-stop.

#[cfg(test)]
mod tests {
    use auctioneer_adapter_axum::{envelope::resource_profile, timer::TokioTimer};
    use auctioneer_config_data::types::MediaType;
    use auctioneer_core::config::AuctioneerAppConfig;
    use auctioneer_core::host_primitives::{
        DevRng, SystemClock, axum_production_strategy, boot_gates, bootstrap_adapter_with_envelope,
        stream_gate,
    };
    use auctioneer_provider::test_support::serving_catalog;
    use auctioneer_runtime::{Clock as _, NoopDecodeCooperator};
    use axum::Router;
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::{HeaderMap, Method, Request, StatusCode};
    use axum::routing::post;
    use edgezero_adapter_axum::dev_server::{AxumDevServer, AxumDevServerConfig};
    use edgezero_adapter_axum::outbound::AxumOutboundClient;
    use edgezero_adapter_axum::outbound_executor::{
        AxumOutboundExecutor, AxumOutboundExecutorHandle,
    };
    use edgezero_adapter_axum::trusted_proxy::{ForwardingHeaderFamily, TrustedProxyPolicy};
    use edgezero_core::app::App;
    use edgezero_core::blob_envelope::BlobEnvelope;
    use edgezero_core::body::Body;
    use edgezero_core::config_store::{
        BoundedStoreRead, ConfigStore, ConfigStoreError, ConfigStoreHandle, ConfigValue,
    };
    use edgezero_core::ingress::{IngressDispatchOutcome, IngressFraming, IngressHeadAccounting};
    use edgezero_core::outbound::{HttpClient, OutboundTime};
    use edgezero_core::store_registry::{ConfigRegistry, ConfigStoreBinding, StoreRegistry};
    use edgezero_core::time::{Deadline, MonotonicClock, MonotonicInstant};
    use futures::FutureExt as _;
    use serde_json::{Value, json};
    use std::env::{current_exe, temp_dir, var_os};
    use std::fmt::Write as _;
    use std::fs::{self, DirBuilder, File};
    use std::future::pending;
    use std::io::Read as _;
    use std::net::SocketAddr;
    use std::panic::{AssertUnwindSafe, resume_unwind};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, ExitStatus, Stdio, id};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread::{panicking, park, sleep as thread_sleep};
    use std::time::{Duration, Instant};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::{mpsc, oneshot};
    use tokio::time::{sleep, timeout};

    const WAIT: Duration = Duration::from_secs(10);
    const CHILD_WAIT: Duration = Duration::from_mins(30);
    const FORCED_WAIT: Duration = Duration::from_millis(100);
    const REAP_WAIT: Duration = Duration::from_secs(2);
    const CAPTURE_LIMIT: u64 = 0x8000;
    const CHILD_CASE: &str = "AUCTIONEER__TEST__PRIVACY_WIRE_CASE";
    const CHILD_DIR: &str = "AUCTIONEER__TEST__PRIVACY_WIRE_DIR";
    const TEST_NAME: &str =
        "tests::handler_privacy_denials_and_allowed_context_reach_the_real_bidder_socket";
    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
    const LOCAL_ENDPOINT: &str = "http://127.0.0.1:8787/openrtb2/auction";
    const BIDDER_ALIAS: &str = "fake_privacy_wire";
    const ID_PATHS: &[&str] = &[
        "/user/id",
        "/user/buyeruid",
        "/user/yob",
        "/user/gender",
        "/user/eids",
        "/user/ext/eids",
        "/device/ifa",
    ];
    const FPD_PATHS: &[&str] = &[
        "/user/keywords",
        "/user/kwarray",
        "/user/data",
        "/user/ext/data",
    ];
    const OPAQUE_PATHS: &[&str] = &[
        "/user/sha256email",
        "/device/uid2",
        "/device/ext/context",
        "/device/geo/ext",
        "/user/geo/ext",
    ];
    const GEO_PATHS: &[&str] = &["/device/geo/zip", "/user/geo/zip"];
    const TID_PATHS: &[&str] = &["/source/tid", "/imp/0/ext/tid"];
    const CONTEXT_PATHS: &[&str] = &[
        "/id",
        "/imp/0/id",
        "/site/publisher/id",
        "/device/make",
        "/device/model",
        "/device/h",
        "/device/w",
        "/device/language",
        "/device/ext/prebid/interstitial",
        "/device/geo/country",
        "/device/geo/region",
        "/device/geo/city",
        "/user/geo/country",
        "/user/geo/city",
        "/regs/us_privacy",
    ];

    #[derive(Clone, Copy, Debug)]
    struct WirePolicy {
        enforce_ccpa: bool,
        transmit_ufpd: bool,
        transmit_precise_geo: bool,
        transmit_tid: bool,
    }

    struct FixedStore(ConfigValue);

    struct ChildFixture {
        child: Option<Child>,
        directory: PathBuf,
        removed: bool,
    }

    impl ChildFixture {
        fn start(case: &str) -> Self {
            let directory = temp_dir().join(format!(
                "auctioneer-privacy-wire-{}-{}",
                id(),
                NEXT_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            DirBuilder::new()
                .create(&directory)
                .expect("private child directory");
            let mut fixture = Self {
                child: None,
                directory,
                removed: false,
            };
            let stdout =
                File::create(fixture.directory.join("stdout")).expect("child stdout capture");
            let stderr =
                File::create(fixture.directory.join("stderr")).expect("child stderr capture");
            fixture.child = Some(
                Command::new(current_exe().expect("current test binary"))
                    .env_clear()
                    .env(CHILD_CASE, case)
                    .env(CHILD_DIR, &fixture.directory)
                    .args([
                        "--exact",
                        TEST_NAME,
                        "--test-threads=1",
                        "--nocapture",
                        "--color=never",
                    ])
                    .stdin(Stdio::null())
                    .stdout(stdout)
                    .stderr(stderr)
                    .spawn()
                    .expect("exact-selector child starts"),
            );
            fixture
        }

        fn process_id(&self) -> u32 {
            self.child.as_ref().expect("child remains owned").id()
        }

        fn captures_bounded(&self) {
            for name in ["stdout", "stderr"] {
                assert!(
                    fs::metadata(self.directory.join(name))
                        .expect("capture metadata")
                        .len()
                        <= CAPTURE_LIMIT,
                    "child {name} exceeded its capture bound"
                );
            }
        }

        fn capture(&self, name: &str) -> Vec<u8> {
            let mut bytes = Vec::new();
            File::open(self.directory.join(name))
                .expect("child capture opens")
                .take(CAPTURE_LIMIT.checked_add(1).expect("capture sentinel fits"))
                .read_to_end(&mut bytes)
                .expect("bounded child capture reads");
            assert!(u64::try_from(bytes.len()).unwrap() <= CAPTURE_LIMIT);
            bytes
        }

        fn wait_until(&mut self, deadline: Instant) -> (Option<ExitStatus>, bool) {
            loop {
                self.captures_bounded();
                if let Some(status) = self
                    .child
                    .as_mut()
                    .expect("child remains owned")
                    .try_wait()
                    .expect("poll child")
                {
                    return (Some(status), false);
                }
                if Instant::now() >= deadline {
                    let status = self
                        .kill_and_reap()
                        .expect("watchdog terminates and observes child reap");
                    return (Some(status), true);
                }
                thread_sleep(Duration::from_millis(10));
            }
        }

        fn kill_and_reap(&mut self) -> Result<ExitStatus, &'static str> {
            let child = self.child.as_mut().ok_or("child missing before reap")?;
            if let Some(status) = child
                .try_wait()
                .map_err(|_error| "poll child before kill failed")?
            {
                return Ok(status);
            }
            child.kill().map_err(|_error| "kill child failed")?;
            let deadline = Instant::now()
                .checked_add(REAP_WAIT)
                .ok_or("child reap deadline overflow")?;
            loop {
                if let Some(status) = child
                    .try_wait()
                    .map_err(|_error| "poll killed child failed")?
                {
                    return Ok(status);
                }
                if Instant::now() >= deadline {
                    return Err("killed child did not reap within its cleanup fence");
                }
                thread_sleep(Duration::from_millis(10));
            }
        }

        fn cleanup(&mut self) -> Result<(), &'static str> {
            if self.child.is_some() {
                self.kill_and_reap()?;
                self.child.take();
            }
            if !self.removed {
                fs::remove_dir_all(&self.directory)
                    .map_err(|_error| "remove child captures failed")?;
                self.removed = true;
            }
            Ok(())
        }
    }

    #[expect(
        clippy::missing_trait_methods,
        reason = "Drop::pin_drop is unstable and mutually exclusive with Drop::drop"
    )]
    impl Drop for ChildFixture {
        fn drop(&mut self) {
            let cleanup = self.cleanup();
            if !panicking() {
                cleanup.expect("child termination, reap and capture removal complete");
            }
        }
    }

    fn write_receipt(directory: &Path, name: &str, receipt: &Value) {
        let pending = directory.join(format!("{name}.pending"));
        fs::write(
            &pending,
            serde_json::to_vec(receipt).expect("receipt serializes"),
        )
        .expect("receipt writes");
        fs::rename(pending, directory.join(name)).expect("receipt publishes atomically");
    }

    fn read_receipt(path: &Path) -> Value {
        let mut bytes = Vec::new();
        File::open(path)
            .expect("receipt opens")
            .take(1_025)
            .read_to_end(&mut bytes)
            .expect("bounded receipt reads");
        assert!(bytes.len() <= 1_024);
        serde_json::from_slice(&bytes).expect("receipt is JSON")
    }

    fn normal_child() {
        let deadline = Instant::now()
            .checked_add(CHILD_WAIT)
            .expect("normal child deadline");
        let mut fixture = ChildFixture::start("normal");
        let process_id = fixture.process_id();
        let (status, timed_out) = fixture.wait_until(deadline);
        let stdout = String::from_utf8(fixture.capture("stdout")).expect("libtest stdout is UTF-8");
        let stderr = String::from_utf8(fixture.capture("stderr")).expect("fixture stderr is UTF-8");
        let receipt = status
            .filter(ExitStatus::success)
            .map(|_status| read_receipt(&fixture.directory.join("complete")));
        let directory = fixture.directory.clone();
        fixture
            .cleanup()
            .expect("normal child reaped and captures removed");
        assert!(!directory.exists());
        assert!(
            !timed_out,
            "normal child exceeded its aggregate watchdog: {stderr}"
        );
        assert!(
            status.is_some_and(|exit| exit.success()),
            "normal child failed: {stdout}\n{stderr}"
        );
        assert_eq!(
            receipt,
            Some(
                json!({"pid": process_id, "legacy": 16_u64, "managed": 64_u64, "requests": 80_u64})
            )
        );
        assert_eq!(
            stdout
                .lines()
                .filter(|line| *line == "running 1 test")
                .count(),
            1
        );
        let passed = format!("test {TEST_NAME} ... ok");
        assert_eq!(stdout.lines().filter(|line| *line == passed).count(), 1);
        assert_eq!(
            stdout
                .lines()
                .filter(|line| line.starts_with(
                    "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"
                ))
                .count(),
            1
        );
    }

    async fn forced_watchdog_child() {
        let ready_deadline = Instant::now()
            .checked_add(WAIT)
            .expect("managed worker readiness deadline");
        let mut fixture = ChildFixture::start("blocked");
        let ready_path = fixture.directory.join("ready");
        while !ready_path.exists() {
            fixture.captures_bounded();
            assert!(
                fixture
                    .child
                    .as_mut()
                    .unwrap()
                    .try_wait()
                    .expect("poll starting child")
                    .is_none(),
                "forced child exited before its SDK worker entered the blocking store"
            );
            assert!(
                Instant::now() < ready_deadline,
                "managed SDK worker did not enter the blocking store"
            );
            thread_sleep(Duration::from_millis(10));
        }
        let ready = read_receipt(&ready_path);
        assert_eq!(ready["pid"], fixture.process_id());
        assert_eq!(ready["blocked"], "managed_config_read");
        let address: SocketAddr = ready["address"]
            .as_str()
            .expect("ready receipt address")
            .parse()
            .expect("literal listener address");
        assert!(
            TcpListener::bind(address).await.is_err(),
            "live managed worker owns its advertised port"
        );
        let deadline = Instant::now()
            .checked_add(FORCED_WAIT)
            .expect("forced watchdog deadline");
        let (status, expired) = fixture.wait_until(deadline);
        let observed_reap = fixture
            .child
            .as_mut()
            .unwrap()
            .try_wait()
            .expect("observe child reap")
            .is_some();
        let released_before_fallback = TcpListener::bind(address).await.is_ok();
        let directory = fixture.directory.clone();
        fixture
            .cleanup()
            .expect("forced child is killed, reaped and captures removed even in RED");
        assert!(!directory.exists());
        assert!(
            TcpListener::bind(address).await.is_ok(),
            "cleanup releases the managed listener port"
        );
        assert!(expired, "the forced control must exercise watchdog expiry");
        assert!(
            status.is_some(),
            "expired watchdog returned without terminating and reaping the managed SDK worker"
        );
        assert!(
            status.is_some_and(|exit| !exit.success()),
            "the forced child cannot report success"
        );
        assert!(
            observed_reap,
            "watchdog itself must observe reap before fallback cleanup"
        );
        assert!(
            released_before_fallback,
            "watchdog must release the occupied port before fallback cleanup"
        );
    }

    struct BlockingStore {
        directory: PathBuf,
        address: SocketAddr,
    }

    impl BlockingStore {
        fn block_worker(&self) -> ! {
            write_receipt(
                &self.directory,
                "ready",
                &json!({
                    "pid": id(), "address": self.address.to_string(), "blocked": "managed_config_read"
                }),
            );
            loop {
                park();
            }
        }
    }

    #[async_trait::async_trait(?Send)]
    impl ConfigStore for BlockingStore {
        async fn get(&self, _key: &str) -> Result<Option<ConfigValue>, ConfigStoreError> {
            self.block_worker()
        }

        async fn get_bounded(
            &self,
            _key: &str,
            _clock: &MonotonicClock,
            _deadline: Deadline,
            _max_backend_bytes: u64,
            _max_value_bytes: u64,
        ) -> Result<BoundedStoreRead<ConfigValue>, ConfigStoreError> {
            self.block_worker()
        }
    }

    #[async_trait::async_trait(?Send)]
    impl ConfigStore for FixedStore {
        async fn get(&self, key: &str) -> Result<Option<ConfigValue>, ConfigStoreError> {
            Ok((key == "auctioneer_runtime").then(|| self.0.clone()))
        }

        async fn get_bounded(
            &self,
            key: &str,
            clock: &MonotonicClock,
            deadline: Deadline,
            max_backend_bytes: u64,
            max_value_bytes: u64,
        ) -> Result<BoundedStoreRead<ConfigValue>, ConfigStoreError> {
            if deadline.is_expired_at(clock.now()) {
                return Err(ConfigStoreError::DeadlineExceeded);
            }
            let backend_bytes = u64::try_from(self.0.len())
                .map_err(|_length_error| ConfigStoreError::ValueTooLarge)?;
            if backend_bytes > max_backend_bytes || backend_bytes > max_value_bytes {
                return Err(ConfigStoreError::ValueTooLarge);
            }
            let value = self.get(key).await?;
            if deadline.is_expired_at(clock.now()) {
                return Err(ConfigStoreError::DeadlineExceeded);
            }
            Ok(BoundedStoreRead {
                backend_bytes,
                value,
            })
        }
    }

    struct CapturedRequest {
        headers: HeaderMap,
        body: Vec<u8>,
    }

    async fn capture(
        State(sender): State<mpsc::Sender<CapturedRequest>>,
        headers: HeaderMap,
        body: Bytes,
    ) -> StatusCode {
        sender
            .send(CapturedRequest {
                headers,
                body: body.to_vec(),
            })
            .await
            .expect("capture receiver stays alive until every request finishes");
        StatusCode::NO_CONTENT
    }

    fn fixture() -> Value {
        json!({
            "id": "privacy-wire", "tmax": 5_000_i64, "cur": ["USD"],
            "site": {"publisher": {"id": "wire-account"}},
            "imp": [{"id": "imp-1", "banner": {"w": 300_i32, "h": 250_i32},
                "ext": {"bidder": {(BIDDER_ALIAS): {}}, "tid": "private-imp-tid"}}],
            "user": {"id": "private-user-id", "buyeruid": "private-buyer-id",
                "yob": 2000_i32, "gender": "F", "sha256email": "private-email-hash",
                "eids": [{"source": "ids.example", "uids": [{"id": "private-eid"}]}],
                "keywords": "private-keywords", "kwarray": ["private-keyword"],
                "data": [{"id": "private-user-data"}],
                "ext": {"eids": [{"source": "ids.example", "uids": [{"id": "private-ext-eid"}]}],
                    "data": {"segment": "private-ext-data"}},
                "geo": {"lat": 20.567_89_f64, "lon": -1.238_f64, "country": "USA",
                    "city": "Oakland", "zip": "private-user-zip",
                    "ext": {"location": "private-user-location"}}},
            "device": {"ip": "8.8.4.123", "ipv6": "2001:4860:4860::8844",
                "ifa": "private-ifa", "uid2": "private-device-id",
                "make": "Context maker", "model": "Context model",
                "h": 2556_i64, "w": 1179_i64, "language": "en",
                "ext": {"context": "private-device-context",
                    "prebid": {"interstitial": {"minwidthperc": 75_i32, "minheightperc": 80_i32}}},
                "geo": {"lat": 48.858_844_f64, "lon": -1.125_f64, "country": "USA",
                    "region": "CA", "city": "San Francisco", "zip": "private-device-zip",
                    "ext": {"location": "private-device-location"}}},
            "source": {"tid": "private-source-tid"},
            "regs": {"us_privacy": "1NYN"}
        })
    }

    fn config_registry(
        policy: WirePolicy,
        bidder: &serving_catalog::ServingBidder,
    ) -> ConfigRegistry {
        let config_json = json!({
            "schema_version": 1_u8,
            "host": {
                "aliases": {(BIDDER_ALIAS): bidder.name()},
                "gdpr": {"enabled": false}, "ccpa": {"enforce": policy.enforce_ccpa},
                "lmt": {"enforce": false},
            },
            "features": {"gzip_outbound": false},
            "bidders": {(bidder.name()): {"enabled": true, "implementation": bidder.implementation,
                "settings": {"endpoint": LOCAL_ENDPOINT}}},
            "accounts": {"wire-account": {"privacy": {
                "ipv4": {"anon_keep_bits": 24_i32},
                "ipv6": {"anon_keep_bits": 64_i32},
                "allowactivities": {
                    "transmitUfpd": {"default": policy.transmit_ufpd},
                    "transmitPreciseGeo": {"default": policy.transmit_precise_geo},
                    "transmitTid": {"default": policy.transmit_tid}
                }
            }}}
        });
        let config: AuctioneerAppConfig =
            serde_json::from_value(config_json).expect("fixture uses the real config DTO");
        let envelope = BlobEnvelope::new(
            serde_json::to_value(config).expect("config DTO serializes"),
            "1970-01-01T00:00:00Z".to_owned(),
        );
        let value = serde_json::to_string(&envelope).expect("config envelope serializes");
        StoreRegistry::single_id(
            "auctioneer_runtime".to_owned(),
            ConfigStoreBinding {
                default_key: "auctioneer_runtime".to_owned(),
                handle: ConfigStoreHandle::new(Arc::new(FixedStore(value.into()))),
            },
        )
    }

    fn request(
        fixture: &Value,
        policy: WirePolicy,
        client: &HttpClient,
        bidder: &serving_catalog::ServingBidder,
    ) -> Request<Body> {
        let mut request = Request::builder()
            .method(Method::POST)
            .uri("/openrtb2/auction")
            .header("content-type", "application/json")
            .header("authorization", "Bearer private-browser-token")
            .header("cookie", "browser=private-browser-cookie")
            .header("x-forwarded-for", "8.8.4.123")
            .header("x-real-ip", "8.8.4.123")
            .header("sec-gpc", "1")
            .body(Body::from_bytes(
                serde_json::to_vec(fixture).expect("request serializes"),
            ))
            .expect("request builds");
        request
            .extensions_mut()
            .insert(config_registry(policy, bidder));
        request.extensions_mut().insert(client.clone());
        request
    }

    fn assert_field_disclosure(body: &Value, original: &Value, paths: &[&str], deny: bool) {
        for path in paths {
            assert!(
                original.pointer(path).is_some(),
                "before-state lacks {path}"
            );
            if deny {
                assert!(body.pointer(path).is_none(), "wire leak at {path}");
            } else {
                assert_eq!(body.pointer(path), original.pointer(path), "allow {path}");
            }
        }
    }

    fn assert_wire_disclosure(captured: &CapturedRequest, original: &Value, policy: WirePolicy) {
        let body: Value = serde_json::from_slice(&captured.body).expect("wire body is JSON");
        for path in CONTEXT_PATHS {
            assert_eq!(body.pointer(path), original.pointer(path), "context {path}");
        }
        let deny_ids = policy.enforce_ccpa || !policy.transmit_ufpd;
        let deny_geo = policy.enforce_ccpa || !policy.transmit_precise_geo;
        assert_field_disclosure(&body, original, ID_PATHS, deny_ids);
        assert_field_disclosure(&body, original, FPD_PATHS, !policy.transmit_ufpd);
        assert_field_disclosure(&body, original, OPAQUE_PATHS, deny_ids || deny_geo);
        assert_field_disclosure(&body, original, GEO_PATHS, deny_geo);
        assert_field_disclosure(&body, original, TID_PATHS, !policy.transmit_tid);
        if !policy.transmit_ufpd && deny_geo && !policy.transmit_tid {
            assert!(
                !String::from_utf8_lossy(&captured.body).contains("private-"),
                "fully denied markers must not survive elsewhere on the wire"
            );
        }
        if !deny_ids && !deny_geo {
            assert_eq!(body["device"]["geo"], original["device"]["geo"]);
            assert_eq!(body["user"]["geo"], original["user"]["geo"]);
        }
        if deny_geo {
            assert_eq!(body["device"]["ip"], "8.8.4.0");
            assert_eq!(body["device"]["ipv6"], "2001:4860:4860::");
            assert_eq!(body["device"]["geo"]["lat"], json!(48.86_f64));
            assert_eq!(body["device"]["geo"]["lon"], json!(-1.12_f64));
            assert_eq!(body["user"]["geo"]["lat"], json!(20.57_f64));
            assert_eq!(body["user"]["geo"]["lon"], json!(-1.24_f64));
        } else {
            assert_eq!(body["device"]["ip"], original["device"]["ip"]);
            assert_eq!(body["device"]["ipv6"], original["device"]["ipv6"]);
            for path in [
                "/device/geo/lat",
                "/device/geo/lon",
                "/user/geo/lat",
                "/user/geo/lon",
            ] {
                assert_eq!(body.pointer(path), original.pointer(path), "allow {path}");
            }
        }
        for name in ["authorization", "cookie", "x-forwarded-for", "x-real-ip"] {
            assert!(
                !captured.headers.contains_key(name),
                "wire header leak: {name}"
            );
        }
        assert_eq!(captured.headers["content-type"], "application/json");
        assert_eq!(captured.headers["sec-gpc"], "1");
        assert!(!captured.headers.contains_key("content-encoding"));
    }

    fn boot_outbound_client(executor: AxumOutboundExecutorHandle) -> HttpClient {
        let clock = Arc::new(SystemClock::new());
        let profile = resource_profile();
        bootstrap_adapter_with_envelope(
            profile.boot_envelope(),
            || Arc::<SystemClock>::clone(&clock),
            || Arc::new(DevRng::new()),
            || Arc::new(TokioTimer),
            || Arc::new(NoopDecodeCooperator),
            axum_production_strategy,
        )
        .expect("the shipped adapter boot installs the real wave path");
        let time = OutboundTime::new(
            MonotonicClock::new(move || clock.now_monotonic()),
            |deadline, paired_clock| {
                Box::pin(async move {
                    sleep(
                        deadline
                            .remaining_at(paired_clock.now())
                            .unwrap_or_default(),
                    )
                    .await;
                    Ok(())
                })
            },
        );
        HttpClient::with_client(
            AxumOutboundClient::try_with_time(executor, time)
                .expect("native outbound client builds"),
        )
    }

    fn configured_app() -> App {
        let app =
            App::build::<auctioneer_core::App>(edgezero_core::PlatformMetadata::default()).unwrap();
        let funded = &boot_gates().unwrap().limits;
        assert_eq!(
            app.config_extraction_limits().max_backend_bytes,
            funded.max_runtime_config_bytes
        );
        assert_eq!(
            app.config_extraction_limits().max_blob_bytes,
            funded.max_runtime_config_blob_bytes
        );
        assert_eq!(
            app.config_extraction_limits().max_json_nodes,
            funded.max_config_json_nodes
        );
        app
    }

    async fn dispatch(app: &App, request: Request<Body>) -> Vec<u8> {
        let dispatched = timeout(
            WAIT,
            app.dispatch_ingress(
                request,
                MonotonicInstant::now(),
                IngressHeadAccounting::HostManaged,
                IngressFraming::HostManaged,
            ),
        )
        .await
        .unwrap()
        .unwrap();
        let IngressDispatchOutcome::Response(mut egress) = dispatched else {
            panic!("the configured App has output capacity");
        };
        let response = egress.response_mut();
        let response_bytes = response.body().as_bytes().unwrap().to_vec();
        assert!(response_bytes.len() <= 0x0010_0000);
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "{}",
            String::from_utf8_lossy(&response_bytes)
        );
        drop(egress);
        response_bytes
    }

    fn forwarding_headers(
        family: ForwardingHeaderFamily,
        address: Option<&str>,
    ) -> Vec<(&'static str, String)> {
        let mut headers = vec![
            ("authorization", "Bearer private-browser-token".to_owned()),
            ("cookie", "browser=private-browser-cookie".to_owned()),
            ("true-client-ip", "9.9.9.9".to_owned()),
            ("x-real-ip", "4.2.2.2".to_owned()),
            ("sec-gpc", "1".to_owned()),
        ];
        match family {
            ForwardingHeaderFamily::Forwarded => {
                headers.push(("x-forwarded-for", "1.1.1.1".to_owned()));
                if let Some(candidate) = address {
                    let value = if candidate.contains(':') {
                        format!("for=\"[{candidate}]\"")
                    } else {
                        format!("for={candidate}")
                    };
                    headers.push(("forwarded", value));
                }
            }
            ForwardingHeaderFamily::XForwarded => {
                headers.push(("forwarded", "for=1.1.1.1".to_owned()));
                if let Some(candidate) = address {
                    headers.push(("x-forwarded-for", candidate.to_owned()));
                }
            }
        }
        headers
    }

    async fn dispatch_managed(address: SocketAddr, input: &Value, headers: &[(&str, String)]) {
        timeout(WAIT, async {
            let body = serde_json::to_vec(input).expect("managed request serializes");
            let mut request = format!(
                "POST /openrtb2/auction HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
                body.len()
            );
            for (name, value) in headers {
                write!(request, "{name}: {value}\r\n").expect("request headers format");
            }
            request.push_str("\r\n");
            let mut stream = TcpStream::connect(address).await.expect("managed listener accepts");
            stream.write_all(request.as_bytes()).await.expect("request head writes");
            stream.write_all(&body).await.expect("request body writes");
            let mut response = Vec::new();
            stream.take(0x0010_0001).read_to_end(&mut response).await.expect("response reads");
            assert!(response.len() <= 0x0010_0000);
            assert!(
                response.starts_with(b"HTTP/1.1 200 "),
                "managed HTTP response: {}",
                String::from_utf8_lossy(&response)
            );
            let body_offset = response.windows(4).position(|part| part == b"\r\n\r\n")
                .and_then(|offset| offset.checked_add(4))
                .expect("HTTP response head terminates within the response");
            let json: Value = serde_json::from_slice(&response[body_offset..])
                .expect("managed response is auction JSON");
            assert!(
                json.pointer("/ext/errors")
                    .is_none_or(|errors| errors.as_object().is_some_and(serde_json::Map::is_empty)),
                "managed auction must not mask transport errors: {json}"
            );
        }).await.expect("managed request completes within the watchdog");
    }

    fn assert_managed_disclosure(
        captured: &CapturedRequest,
        body: &Value,
        input: &Value,
        restricted: bool,
    ) {
        assert_field_disclosure(body, input, ID_PATHS, restricted);
        assert_field_disclosure(body, input, FPD_PATHS, false);
        assert_field_disclosure(body, input, OPAQUE_PATHS, restricted);
        assert_field_disclosure(body, input, GEO_PATHS, restricted);
        assert_field_disclosure(body, input, TID_PATHS, false);
        for name in [
            "authorization",
            "cookie",
            "true-client-ip",
            "x-real-ip",
            "x-forwarded-for",
            "forwarded",
        ] {
            assert!(
                !captured.headers.contains_key(name),
                "managed wire header leak: {name}"
            );
        }
        assert_eq!(captured.headers["sec-gpc"], "1");
        assert_eq!(stream_gate().unwrap().in_flight(), 0);
    }

    async fn managed_forwarding_cases(
        address: SocketAddr,
        family: ForwardingHeaderFamily,
        trusted: bool,
        restricted: bool,
        receiver: &mut mpsc::Receiver<CapturedRequest>,
    ) -> usize {
        let mut dispatched = 0_usize;
        for (assertion, expected) in [
            (Some("8.8.4.123"), Some(("ip", "8.8.4.123", "8.8.4.0"))),
            (
                Some("2001:4860:4860::8844"),
                Some(("ipv6", "2001:4860:4860::8844", "2001:4860:4860::")),
            ),
            (None, None),
            (Some("not-an-ip"), None),
        ] {
            let mut input = fixture();
            let device = input["device"].as_object_mut().unwrap();
            assert_eq!(device.remove("ip"), Some(json!("8.8.4.123")));
            assert_eq!(device.remove("ipv6"), Some(json!("2001:4860:4860::8844")));
            assert!(input.pointer("/device/ip").is_none());
            assert!(input.pointer("/device/ipv6").is_none());
            let headers = forwarding_headers(family, assertion);
            dispatch_managed(address, &input, &headers).await;
            let captured = timeout(WAIT, receiver.recv())
                .await
                .expect("managed auction reaches the real bidder socket")
                .expect("capture channel stays open");
            let body: Value = serde_json::from_slice(&captured.body).expect("wire body is JSON");
            let accepted = expected.filter(|_| trusted);
            for slot in ["ip", "ipv6"] {
                let expected_address = accepted.and_then(|(field, full, redacted)| {
                    (field == slot).then_some(if restricted { redacted } else { full })
                });
                assert_eq!(
                    body["device"].get(slot).and_then(Value::as_str),
                    expected_address,
                    "{family:?}, peer {address}, trusted {trusted}, restricted {restricted}, assertion {assertion:?}, slot {slot}"
                );
            }
            assert_managed_disclosure(&captured, &body, &input, restricted);
            dispatched = dispatched.checked_add(1).expect("managed case count fits");
        }
        dispatched
    }

    async fn serve_managed_forwarding(
        bidder: &serving_catalog::ServingBidder,
        receiver: &mut mpsc::Receiver<CapturedRequest>,
        family: ForwardingHeaderFamily,
        bind: &str,
        trusted_network: &str,
        trusted: bool,
        restricted: bool,
    ) -> usize {
        let policy = WirePolicy {
            enforce_ccpa: restricted,
            transmit_ufpd: true,
            transmit_precise_geo: true,
            transmit_tid: true,
        };
        let listener = TcpListener::bind(bind)
            .await
            .expect("managed listener binds");
        let address = listener.local_addr().expect("managed listener address");
        let server = AxumDevServer::with_config(
            configured_app(),
            AxumDevServerConfig {
                addr: address,
                enable_ctrl_c: false,
                ..AxumDevServerConfig::default()
            },
        )
        .with_config_registry(config_registry(policy, bidder))
        .with_trusted_proxy_policy(
            TrustedProxyPolicy::new(
                family,
                [if trusted {
                    trusted_network
                } else {
                    "192.0.2.0/24"
                }],
            )
            .expect("literal peer policy validates"),
        );
        let (shutdown, stopped) = oneshot::channel();
        let mut server_task = tokio::spawn(async move {
            server
                .serve(listener, async {
                    let _stopped = stopped.await;
                })
                .await
        });
        let outcome = AssertUnwindSafe(managed_forwarding_cases(
            address, family, trusted, restricted, receiver,
        ))
        .catch_unwind()
        .await;
        let _sent = shutdown.send(());
        let joined = timeout(WAIT, &mut server_task).await;
        if joined.is_err() {
            server_task.abort();
            let _cancelled = server_task.await;
            // Only the async wrapper is joined here. The supervising child
            // process boundary owns hard cleanup of the SDK's blocking worker.
            panic!("managed server did not stop within its watchdog");
        }
        joined
            .expect("managed server shuts down within the watchdog")
            .expect("managed server task does not panic")
            .expect("managed server stops cleanly");
        match outcome {
            Ok(dispatched) => dispatched,
            Err(panic) => resume_unwind(panic),
        }
    }

    async fn managed_forwarding_scenario(
        bidder: &serving_catalog::ServingBidder,
        receiver: &mut mpsc::Receiver<CapturedRequest>,
    ) -> usize {
        let mut dispatched = 0_usize;
        for family in [
            ForwardingHeaderFamily::Forwarded,
            ForwardingHeaderFamily::XForwarded,
        ] {
            for (bind, trusted_network) in [("127.0.0.1:0", "127.0.0.0/8"), ("[::1]:0", "::1/128")]
            {
                for trusted in [true, false] {
                    for restricted in [false, true] {
                        let completed = serve_managed_forwarding(
                            bidder,
                            receiver,
                            family,
                            bind,
                            trusted_network,
                            trusted,
                            restricted,
                        )
                        .await;
                        dispatched = dispatched
                            .checked_add(completed)
                            .expect("managed matrix count fits");
                    }
                }
            }
        }
        assert_eq!(
            dispatched, 64,
            "every managed forwarding/privacy combination executes"
        );
        assert!(
            receiver.try_recv().is_err(),
            "exactly 64 managed auctions reach the socket"
        );
        dispatched
    }

    async fn blocked_worker_scenario(executor: AxumOutboundExecutorHandle, directory: PathBuf) {
        let _client = boot_outbound_client(executor);
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("blocked managed listener binds");
        let address = listener.local_addr().expect("blocked listener address");
        let registry = StoreRegistry::single_id(
            "auctioneer_runtime".to_owned(),
            ConfigStoreBinding {
                default_key: "auctioneer_runtime".to_owned(),
                handle: ConfigStoreHandle::new(Arc::new(BlockingStore { directory, address })),
            },
        );
        let server = AxumDevServer::with_config(
            configured_app(),
            AxumDevServerConfig {
                addr: address,
                enable_ctrl_c: false,
                ..AxumDevServerConfig::default()
            },
        )
        .with_config_registry(registry)
        .with_trusted_proxy_policy(TrustedProxyPolicy::no_trust());
        let _server_task = tokio::spawn(async move { server.serve(listener, pending()).await });
        dispatch_managed(address, &fixture(), &[]).await;
        panic!("the blocking store must hold the actual managed worker until the parent kills it");
    }

    #[tokio::test]
    async fn handler_privacy_denials_and_allowed_context_reach_the_real_bidder_socket() {
        let Some(case) = var_os(CHILD_CASE) else {
            normal_child();
            forced_watchdog_child().await;
            return;
        };
        let directory = PathBuf::from(var_os(CHILD_DIR).expect("child directory is explicit"));
        let mut executor = AxumOutboundExecutor::new();
        let handle = executor.handle();
        match case.to_str().expect("UTF-8 child selector") {
            "normal" => {
                let (legacy, managed) = executor
                    .run_until(Box::pin(privacy_wire_scenario(handle)))
                    .await;
                let requests = legacy
                    .checked_add(managed)
                    .expect("full request count fits");
                assert_eq!(requests, 80);
                write_receipt(
                    &directory,
                    "complete",
                    &json!({"pid": id(), "legacy": legacy, "managed": managed, "requests": requests}),
                );
            }
            "blocked" => {
                executor
                    .run_until(Box::pin(blocked_worker_scenario(handle, directory)))
                    .await;
            }
            _ => panic!("only fixed privacy-wire child cases are accepted"),
        }
    }

    fn assert_complete_disclosure_fixture(original: &Value) {
        for path in ID_PATHS
            .iter()
            .chain(FPD_PATHS)
            .chain(OPAQUE_PATHS)
            .chain(GEO_PATHS)
            .chain(TID_PATHS)
            .chain(CONTEXT_PATHS)
        {
            assert!(
                original.pointer(path).is_some(),
                "before-state lacks {path}"
            );
        }
    }

    fn published_local_bidder() -> serving_catalog::ServingBidder {
        let mut local_bidders: Vec<_> = serving_catalog::published()
            .into_iter()
            .filter(|row| {
                let info = row.info;
                !info.disabled
                    && info.default_enabled == Some(false)
                    && info.endpoint.is_none()
                    && info.endpoint_macros.is_empty()
                    && info.endpoint_compression.is_none()
                    && info.capabilities.site.contains(&MediaType::Banner)
                    && row.owner_expected_request_body.as_ref() == Some(&row.owner_request)
            })
            .collect();
        assert_eq!(
            local_bidders.len(),
            1,
            "one explicitly configurable passthrough is required"
        );
        local_bidders
            .pop()
            .expect("the configured published passthrough exists")
    }

    async fn privacy_wire_scenario(executor: AxumOutboundExecutorHandle) -> (usize, usize) {
        let bidder = published_local_bidder();
        let endpoint = url::Url::parse(LOCAL_ENDPOINT).unwrap();
        assert_eq!(endpoint.scheme(), "http");
        assert_eq!(endpoint.host_str(), Some("127.0.0.1"));
        let listener = TcpListener::bind((
            "127.0.0.1",
            endpoint.port().expect("the local bidder declares its port"),
        ))
        .await
        .expect("the shipped local bidder port must be free; never skip this test");
        let (sender, mut receiver) = mpsc::channel(1);
        let router = Router::new()
            .route(endpoint.path(), post(capture))
            .with_state(sender);
        let (shutdown, stopped) = oneshot::channel();
        let mut server = tokio::spawn(async move {
            axum::serve(listener, router)
                .with_graceful_shutdown(async {
                    let _stopped = stopped.await;
                })
                .await
                .expect("fixture server runs");
        });

        let outcome = AssertUnwindSafe(async {
            let client = boot_outbound_client(executor);
            let app = configured_app();
            let original = fixture();
            assert_complete_disclosure_fixture(&original);
            let mut legacy = 0_usize;

        for mask in 0_u8..16 {
            let policy = WirePolicy {
                enforce_ccpa: mask & 1 != 0,
                transmit_ufpd: mask & 2 == 0,
                transmit_precise_geo: mask & 4 == 0,
                transmit_tid: mask & 8 == 0,
            };
            let response_bytes = dispatch(&app, request(&original, policy, &client, &bidder)).await;
            let response_json: Value =
                serde_json::from_slice(&response_bytes).expect("auction JSON");
            assert!(
                response_json
                    .pointer("/ext/errors")
                    .is_none_or(|errors| errors.as_object().is_some_and(serde_json::Map::is_empty)),
                "successful transport must not be an empty auction masking an error: {response_json}"
            );
            let captured = timeout(WAIT, receiver.recv())
                .await
                .expect("a real socket request is required")
                .expect("capture channel stays open");
            assert_wire_disclosure(&captured, &original, policy);
            assert_eq!(
                stream_gate()
                    .expect("boot installed the stream gate")
                    .in_flight(),
                0,
                "the handler releases real-transport permits"
            );
            legacy = legacy.checked_add(1).expect("legacy case count fits");
        }
        assert!(
            receiver.try_recv().is_err(),
            "exactly sixteen requests must be sent"
        );
            assert_eq!(legacy, 16);
            let managed = managed_forwarding_scenario(&bidder, &mut receiver).await;
            (legacy, managed)
        }).catch_unwind().await;
        shutdown.send(()).expect("fixture server is still running");
        let joined = timeout(WAIT, &mut server).await;
        if joined.is_err() {
            server.abort();
            let _cancelled = server.await;
            panic!("fixture server did not stop within its watchdog");
        }
        joined
            .expect("fixture server shuts down within the watchdog")
            .expect("fixture server does not panic");
        match outcome {
            Ok(counts) => counts,
            Err(panic) => resume_unwind(panic),
        }
    }
}
