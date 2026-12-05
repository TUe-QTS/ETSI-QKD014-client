use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Debug, PartialEq, Eq, Clone, Serialize)]
pub struct KeyRequest<'a> {
    pub number: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
    // ETSI GS QKD 014 names this field additional_slave_SAE_IDs, and it is optional.
    #[serde(
        rename = "additional_slave_SAE_IDs",
        skip_serializing_if = "<[_]>::is_empty"
    )]
    pub additional_target_sae_ids: &'a [&'a str],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension_mandatory: Option<&'a [Map<String, Value>]>,
}

#[cfg(test)]
mod tests {
    use super::KeyRequest;

    #[test]
    fn additional_sae_ids_use_etsi_field_name() {
        let request = KeyRequest {
            number: 1,
            size: Some(256),
            additional_target_sae_ids: &["sae-3", "sae-4"],
            extension_mandatory: None,
        };
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"number":1,"size":256,"additional_slave_SAE_IDs":["sae-3","sae-4"]}"#
        );
    }

    #[test]
    fn empty_additional_sae_ids_are_left_out() {
        let request = KeyRequest {
            number: 2,
            size: None,
            additional_target_sae_ids: &[],
            extension_mandatory: None,
        };
        assert_eq!(serde_json::to_string(&request).unwrap(), r#"{"number":2}"#);
    }
}
