//! Structured (JSON) logging.

use tracing::{Subscriber, level_filters::LevelFilter};
use tracing_subscriber::{
    EnvFilter, Layer,
    filter::{FilterExt, dynamic_filter_fn},
    fmt::MakeWriter,
    registry::LookupSpan,
};

/// One JSON object per line. A `directives` value that does not parse falls back to `info`.
pub fn json_layer<S, W>(directives: &str, writer: W) -> impl Layer<S>
where
    S: Subscriber + for<'span> LookupSpan<'span>,
    W: for<'writer> MakeWriter<'writer> + Send + Sync + 'static,
{
    let directives = EnvFilter::try_new(directives).unwrap_or_else(|_| EnvFilter::new("info"));
    // Lets everything through, but keeps `tracing` from caching that a span or event is always
    // enabled. Without it, a library that asks whether a level is enabled and then logs nothing
    // (sqlx does, on every query) makes the next span or event disappear, traces included.
    let uncached = dynamic_filter_fn(|_, _| true).with_max_level_hint(LevelFilter::TRACE);
    tracing_subscriber::fmt::layer()
        .json()
        .flatten_event(true)
        .with_current_span(false)
        .with_span_list(false)
        .with_writer(writer)
        .with_filter(directives.and(uncached))
}
