use super::*;
use crate::{Preferences, Settings};
use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::io::{self, Write};
use std::sync::{Arc, Barrier, Mutex};
use tracing::{Event, Metadata, Subscriber, field, span, subscriber};

#[derive(Default, Debug)]
struct Fields(BTreeMap<String, String>);

impl field::Visit for Fields {
    fn record_debug(&mut self, field: &field::Field, value: &dyn std::fmt::Debug) {
        self.0.insert(field.name().into(), format!("{value:?}"));
    }
}

type Events = Arc<Mutex<Vec<(Level, Fields)>>>;

struct Capture {
    events: Events,
    debug: bool,
    fail: bool,
}

impl Subscriber for Capture {
    fn enabled(&self, meta: &Metadata<'_>) -> bool {
        *meta.level()
            <= if self.debug {
                Level::DEBUG
            } else {
                Level::INFO
            }
    }

    fn event(&self, event: &Event<'_>) {
        let meta = event.metadata();
        assert_eq!(meta.target(), "hub_core");
        assert_eq!(meta.name(), "operation");
        assert_eq!(meta.fields().len(), 4);
        let mut fields = Fields::default();
        event.record(&mut fields);
        if self.fail {
            let mut sink = &mut [][..];
            let failure = writeln!(sink, "{fields:?}").unwrap_err();
            assert_eq!(failure.kind(), io::ErrorKind::WriteZero);
        }
        self.events.lock().unwrap().push((*meta.level(), fields));
    }

    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
        panic!("unexpected span")
    }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {
        unreachable!()
    }
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {
        unreachable!()
    }
    fn enter(&self, _: &span::Id) {
        unreachable!()
    }
    fn exit(&self, _: &span::Id) {
        unreachable!()
    }
}

#[derive(Debug, thiserror::Error)]
#[error("private input {input}")]
struct Fault {
    input: String,
    #[source]
    cause: io::Error,
}

impl Fault {
    fn outcome(&self) -> Outcome {
        Outcome::Failure(Code::SyntheticFault)
    }
}

const MARKERS: [&str; 5] = [
    "https://private.invalid/feed",
    "/private/profile",
    "hidden-title",
    "secret-query",
    "nested-marker",
];

#[test]
fn scoped_capture_has_only_safe_fields_at_each_level() {
    let fault = Fault {
        input: MARKERS[..4].join(" "),
        cause: io::Error::other(MARKERS[4]),
    };
    assert_eq!(fault.source().unwrap().to_string(), MARKERS[4]);
    for debug in [false, true] {
        let events = Events::default();
        let ids = [
            CorrelationId::next(),
            CorrelationId::next(),
            CorrelationId::next(),
        ];
        let elapsed = Duration::from_micros(12345);
        subscriber::with_default(
            Capture {
                events: events.clone(),
                debug,
                fail: false,
            },
            || {
                emit(Operation::OpenProfile, ids[0], elapsed, Outcome::Success);
                let report = Preferences::validate(0).unwrap_err().report();
                emit(
                    report.operation,
                    ids[1],
                    elapsed,
                    Outcome::Failure(report.code),
                );
                emit(Operation::PreserveProfile, ids[2], elapsed, fault.outcome());
            },
        );
        let captured = events.lock().unwrap();
        let rendered = format!("{captured:?}");
        for marker in MARKERS {
            assert!(!rendered.contains(marker));
        }
        let mut events = captured.iter();
        for (id, level, op, result) in [
            (ids[0], Level::INFO, "openProfile", "success"),
            (ids[1], Level::WARN, "validateSettings", "invalidPreference"),
            (ids[2], Level::ERROR, "preserveProfile", "syntheticFault"),
        ] {
            for expected in [level, Level::DEBUG]
                .into_iter()
                .take(if debug { 2 } else { 1 })
            {
                let (actual, fields) = events.next().unwrap();
                assert_eq!(*actual, expected);
                assert_eq!(
                    fields.0,
                    BTreeMap::from([
                        ("operation".into(), format!("{op:?}")),
                        ("correlationId".into(), id.0.to_string()),
                        ("elapsedMs".into(), "12".into()),
                        ("outcome".into(), format!("{result:?}")),
                    ])
                );
            }
        }
        assert!(events.next().is_none());
    }
}

#[test]
fn absent_subscriber_and_failed_write_preserve_rejection() {
    let reject = || {
        let mut settings = Settings::new(Preferences::validate(1).unwrap());
        let report = settings.replace(4).unwrap_err().report();
        emit(
            report.operation,
            CorrelationId::next(),
            Duration::ZERO,
            Outcome::Failure(report.code),
        );
        (settings.snapshot(), report)
    };
    let baseline = reject();
    assert_eq!(baseline.0.max_refreshes(), 1);
    assert_eq!(baseline.1.code, Code::InvalidPreference);
    let events = Events::default();
    let result = subscriber::with_default(
        Capture {
            events: events.clone(),
            debug: false,
            fail: true,
        },
        reject,
    );
    assert_eq!(events.lock().unwrap().len(), 1);
    assert_eq!(result, baseline);
}

#[test]
fn simultaneous_operations_get_distinct_ids() {
    let start = Barrier::new(8);
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    CorrelationId::next()
                })
            })
            .collect();
        let ids: HashSet<_> = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect();
        assert_eq!(ids.len(), 8);
    });
}
