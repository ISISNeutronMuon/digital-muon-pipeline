use crate::FlatbufferJsonCommands;
use digital_muon_common::flatbuffer_json::{deserialize, serialize};
use miette::IntoDiagnostic;
use std::io::Read;

pub(crate) fn run(cmd: FlatbufferJsonCommands) -> miette::Result<()> {
    match cmd {
        FlatbufferJsonCommands::Encode { file } => {
            let mut input = String::new();
            std::io::stdin()
                .read_to_string(&mut input)
                .into_diagnostic()?;
            let payload = encode_json(&input)?;
            std::fs::write(file, payload).into_diagnostic()?;
            Ok(())
        }
        FlatbufferJsonCommands::Decode { file } => {
            let payload = std::fs::read(file).into_diagnostic()?;
            let json = decode_json(&payload)?;
            println!("{json}");
            Ok(())
        }
    }
}

fn encode_json(json: &str) -> miette::Result<Vec<u8>> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| miette::miette!("Invalid JSON input: {e}"))?;
    serialize(&value).map_err(|e| miette::miette!("Failed to encode FlatBuffer: {e}"))
}

fn decode_json(payload: &[u8]) -> miette::Result<String> {
    let value: serde_json::Value = deserialize(payload)
        .map_err(|e| miette::miette!("Failed to decode FlatBuffer: {e}"))?;
    serde_json::to_string_pretty(&value)
        .map_err(|e| miette::miette!("Failed to format JSON: {e}"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_round_trip() {
        let input = r#"{"name": "muon", "value": 42}"#;
        let encoded = encode_json(input).unwrap();
        let decoded = decode_json(&encoded).unwrap();
        let expected: serde_json::Value = serde_json::from_str(input).unwrap();
        let actual: serde_json::Value = serde_json::from_str(&decoded).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_invalid_json_rejected() {
        assert!(encode_json(r#"{"name": }"#).is_err());
        assert!(encode_json("").is_err());
    }

    #[test]
    fn test_non_json_buffer_rejected() {
        assert!(decode_json(b"not a flatbuffer").is_err());
    }
}