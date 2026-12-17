use flatbuffers::{FlatBufferBuilder, InvalidFlatbuffer};
use isis_streaming_data_types::flatbuffers_generated::json_json::{
    JsonData, JsonDataArgs, finish_json_data_buffer, json_data_buffer_has_identifier,
    root_as_json_data,
};
use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

/// Errors that can occur when converting messages to or from the `json` FlatBuffer schema.
#[derive(Debug, Error)]
pub enum JsonFlatbufferError {
    #[error("JSON (de)serialisation failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unexpected FlatBuffer identifier (expected \"json\")")]
    UnexpectedMessageType,
    #[error("invalid FlatBuffer message: {0}")]
    InvalidFlatbuffer(#[from] InvalidFlatbuffer),
    #[error("missing `json` field in JsonData FlatBuffer")]
    MissingJsonField,
}

/// Serialises `msg` to compact JSON and wraps it in the `json` FlatBuffer schema.
pub fn serialize<T: Serialize>(msg: T) -> Result<Vec<u8>, JsonFlatbufferError> {
    let json = serde_json::to_string(&msg)?;
    let mut fbb = FlatBufferBuilder::new();
    let json_offset = fbb.create_string(&json);
    let message = JsonData::create(
        &mut fbb,
        &JsonDataArgs {
            json: Some(json_offset),
        },
    );
    finish_json_data_buffer(&mut fbb, message);
    Ok(fbb.finished_data().to_vec())
}

/// Unwraps a `json` FlatBuffer message and deserialises its compact JSON payload into `T`.
pub fn deserialize<T: DeserializeOwned>(payload: &[u8]) -> Result<T, JsonFlatbufferError> {
    if !json_data_buffer_has_identifier(payload) {
        return Err(JsonFlatbufferError::UnexpectedMessageType);
    }
    let json_data = root_as_json_data(payload)?;
    let json_str = json_data
        .json()
        .ok_or(JsonFlatbufferError::MissingJsonField)?;
    Ok(serde_json::from_str(json_str)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct TestMessage {
        name: String,
        value: i64,
    }

    fn test_message() -> TestMessage {
        TestMessage {
            name: "muon".to_string(),
            value: 42,
        }
    }

    #[test]
    fn test_round_trip() {
        let msg = test_message();
        let encoded = serialize(&msg).unwrap();
        assert!(json_data_buffer_has_identifier(&encoded));
        let decoded: TestMessage = deserialize(&encoded).unwrap();
        assert_eq!(decoded, msg);
    }

    #[test]
    fn test_wrapped_json_is_compact() {
        let msg = test_message();
        let expected_json = serde_json::to_string(&msg).unwrap();
        let encoded = serialize(&msg).unwrap();
        let json_data = root_as_json_data(&encoded).unwrap();
        assert_eq!(json_data.json(), Some(expected_json.as_str()));
    }

    #[test]
    fn test_unexpected_message_type() {
        let raw_json = r#"{"name": "muon", "value": 42}"#;
        assert!(matches!(
            deserialize::<TestMessage>(raw_json.as_bytes()),
            Err(JsonFlatbufferError::UnexpectedMessageType)
        ));
    }

    #[test]
    fn test_invalid_json_payload() {
        let mut fbb = FlatBufferBuilder::new();
        let offset = fbb.create_string("{\"name\": }");
        let message = JsonData::create(&mut fbb, &JsonDataArgs { json: Some(offset) });
        finish_json_data_buffer(&mut fbb, message);

        assert!(matches!(
            deserialize::<TestMessage>(fbb.finished_data()),
            Err(JsonFlatbufferError::Json(_))
        ));
    }

    #[test]
    fn test_missing_json_field() {
        let mut fbb = FlatBufferBuilder::new();
        let message = JsonData::create(&mut fbb, &JsonDataArgs { json: None });
        finish_json_data_buffer(&mut fbb, message);

        assert!(matches!(
            deserialize::<TestMessage>(fbb.finished_data()),
            Err(JsonFlatbufferError::MissingJsonField)
        ));
    }
}
