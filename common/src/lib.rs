pub mod metrics;
pub mod spanned;
pub mod tracer;
mod version;

use clap::Args;
use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use rdkafka::{
    config::ClientConfig,
    consumer::{Consumer, StreamConsumer},
    error::KafkaError,
};

pub type DigitizerId = u8;
pub type Time = u32;
pub type Channel = u32;
pub type Intensity = u16;

pub type FrameNumber = u32;
pub type SampleRate = u64;

pub const CHANNELS_PER_DIGITIZER: usize = 8;

pub fn channel_index(digitizer_index: usize, channel_index: usize) -> usize {
    (digitizer_index * CHANNELS_PER_DIGITIZER) + channel_index
}

/// Parses a UTC timestamp supplied as a command-line argument.
///
/// Accepts the strict RFC 3339 forms supported by [Timestamp]'s `FromStr`
/// implementation, plus the lenient forms that `chrono`'s `FromStr` accepted:
/// - a space between the datetime and a numeric offset,
///   e.g. `2025-01-01 12:00:00 +0000`
/// - a `UTC` zone suffix, e.g. `2025-01-01 12:00:00.123 UTC`, which is
///   interpreted as UTC.
pub fn parse_timestamp_arg(input: &str) -> Result<Timestamp, String> {
    if let Ok(timestamp) = input.parse::<Timestamp>() {
        return Ok(timestamp);
    }
    let compacted = input.replace(" +", "+").replace(" -", "-");
    if let Ok(timestamp) = compacted.parse::<Timestamp>() {
        return Ok(timestamp);
    }
    if let Some(without_suffix) = input.strip_suffix(" UTC")
        && let Ok(datetime) = without_suffix.parse::<DateTime>()
        && let Ok(zoned) = datetime.to_zoned(TimeZone::UTC)
    {
        return Ok(zoned.timestamp());
    }
    Err(format!(
        "Invalid timestamp {input:?}: expected an RFC 3339 timestamp, optionally with a space \
         before a numeric offset or a trailing \" UTC\" zone"
    ))
}

#[derive(Default)]
pub struct EventData {
    pub time: Vec<Time>,
    pub channel: Vec<Channel>,
    pub voltage: Vec<Intensity>,
}

#[derive(Clone, Debug, Args)]
pub struct CommonKafkaOpts {
    /// Address of Kafka message broker, should have format `host:port`
    #[clap(long)]
    pub broker: String,

    /// Optional Kafka username.
    /// If provided, a corresponding password is required.
    #[clap(long)]
    pub username: Option<String>,

    /// Optional Kafka password.
    /// If provided, a corresponding username is requred.
    #[clap(long)]
    pub password: Option<String>,
}

pub fn generate_kafka_client_config(
    broker_address: &String,
    username: &Option<String>,
    password: &Option<String>,
) -> ClientConfig {
    let mut client_config = ClientConfig::new()
        .set("bootstrap.servers", broker_address)
        .set("compression.type", "zstd")
        .clone();

    // Allow for authenticated Kafka connection if details are provided
    if let (Some(sasl_username), Some(sasl_password)) = (username, password) {
        client_config
            .set("sasl.mechanisms", "SCRAM-SHA-256")
            .set("security.protocol", "sasl_plaintext")
            .set("sasl.username", sasl_username)
            .set("sasl.password", sasl_password);
    }
    client_config
}

pub fn create_default_consumer(
    broker_address: &String,
    username: &Option<String>,
    password: &Option<String>,
    consumer_group: &String,
    topics_to_subscribe: Option<&[&str]>,
) -> Result<StreamConsumer, KafkaError> {
    // Setup consumer with arguments and default parameters.
    let consumer: StreamConsumer = generate_kafka_client_config(broker_address, username, password)
        .set("group.id", consumer_group)
        .set("enable.partition.eof", "false")
        .set("session.timeout.ms", "6000")
        .set("enable.auto.commit", "false")
        .create()?;

    // Subscribe to if topics are provided.
    if let Some(topics_to_subscribe) = topics_to_subscribe {
        // Note this fails if the topics list is empty
        consumer.subscribe(topics_to_subscribe)?;
    }

    Ok(consumer)
}
