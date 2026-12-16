//! The warnings and errors of the OpenTelemetry crates, such as a failed export, printed to
//! stderr.
//!
//! The crates log them to `tracing` (their `internal-logs` feature), under targets starting with
//! `opentelemetry`. They are not exported: exporting them could produce more of them.

use std::fmt::{self, Write as _};

use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::layer::Context;
use tracing_subscriber::{registry::LookupSpan, Layer};

/// The prefix of the targets of the OpenTelemetry crates' logs.
const TARGET_PREFIX: &str = "opentelemetry";

/// Prints the events it receives to stderr, one line each.
pub(super) struct StderrLayer;

impl StderrLayer {
    /// The layer, receiving only the warnings and errors of the OpenTelemetry crates.
    pub(super) fn filtered<S>() -> impl Layer<S>
    where
        S: Subscriber + for<'span> LookupSpan<'span>,
    {
        Self.with_filter(Targets::new().with_target(TARGET_PREFIX, Level::WARN))
    }
}

impl<S: Subscriber> Layer<S> for StderrLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let metadata = event.metadata();
        let mut fields = Fields(String::new());
        event.record(&mut fields);
        eprintln!("{} {}:{}", metadata.level(), metadata.target(), fields.0);
    }
}

/// The fields of an event, as ` name=value` pairs.
struct Fields(String);

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        let _ = write!(self.0, " {}={value:?}", field.name());
    }
}
