//! Shared, versioned message types for the ZOLD Connect control and relay planes.
//!
//! This crate deliberately contains no networking or credential storage. It defines
//! the data exchanged by clients and the relay, with validation at trust boundaries.

use serde::{Deserialize, Serialize};

/// Current wire-protocol version.
pub const PROTOCOL_VERSION: u16 = 1;

/// Maximum accepted UTF-8 byte length for identifiers and opaque tokens.
const MAX_FIELD_LEN: usize = 256;

/// A client announces itself before requesting a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientHello {
    pub protocol_version: u16,
    pub device_id: String,
    pub client_version: String,
}

/// A host registers an outbound connection with the relay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostHello {
    pub protocol_version: u16,
    pub device_id: String,
}

/// A single-use grant authorizes one client to join one host session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionJoin {
    pub protocol_version: u16,
    pub session_id: String,
    pub ticket: String,
}

/// The relay confirms a successful session join.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionAccepted {
    pub protocol_version: u16,
    pub session_id: String,
}

/// A bounded, non-sensitive error code. Never put tokens or terminal data here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRejected {
    pub protocol_version: u16,
    pub code: RejectCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RejectCode {
    UnsupportedVersion,
    InvalidRequest,
    Unauthorized,
    Expired,
    AlreadyUsed,
    HostUnavailable,
    RateLimited,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    UnsupportedVersion,
    EmptyField(&'static str),
    FieldTooLong(&'static str),
}

fn validate_version(version: u16) -> Result<(), ValidationError> {
    if version != PROTOCOL_VERSION {
        return Err(ValidationError::UnsupportedVersion);
    }
    Ok(())
}

fn validate_field(value: &str, name: &'static str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ValidationError::EmptyField(name));
    }
    if value.len() > MAX_FIELD_LEN {
        return Err(ValidationError::FieldTooLong(name));
    }
    Ok(())
}

impl ClientHello {
    pub fn validate(&self) -> Result<(), ValidationError> {
        validate_version(self.protocol_version)?;
        validate_field(&self.device_id, "device_id")?;
        validate_field(&self.client_version, "client_version")
    }
}

impl HostHello {
    pub fn validate(&self) -> Result<(), ValidationError> {
        validate_version(self.protocol_version)?;
        validate_field(&self.device_id, "device_id")
    }
}

impl SessionJoin {
    pub fn validate(&self) -> Result<(), ValidationError> {
        validate_version(self.protocol_version)?;
        validate_field(&self.session_id, "session_id")?;
        validate_field(&self.ticket, "ticket")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_client_hello() {
        let hello = ClientHello {
            protocol_version: PROTOCOL_VERSION,
            device_id: "android-termux".into(),
            client_version: "0.1.0".into(),
        };
        assert_eq!(hello.validate(), Ok(()));
    }

    #[test]
    fn rejects_unsupported_protocol_version() {
        let hello = HostHello {
            protocol_version: PROTOCOL_VERSION + 1,
            device_id: "linux-host".into(),
        };
        assert_eq!(hello.validate(), Err(ValidationError::UnsupportedVersion));
    }

    #[test]
    fn rejects_empty_session_ticket() {
        let join = SessionJoin {
            protocol_version: PROTOCOL_VERSION,
            session_id: "session-1".into(),
            ticket: " ".into(),
        };
        assert_eq!(
            join.validate(),
            Err(ValidationError::EmptyField("ticket"))
        );
    }

    #[test]
    fn rejects_oversized_device_id() {
        let hello = ClientHello {
            protocol_version: PROTOCOL_VERSION,
            device_id: "x".repeat(MAX_FIELD_LEN + 1),
            client_version: "0.1.0".into(),
        };
        assert_eq!(
            hello.validate(),
            Err(ValidationError::FieldTooLong("device_id"))
        );
    }

    #[test]
    fn wire_messages_round_trip_as_json() {
        let message = SessionRejected {
            protocol_version: PROTOCOL_VERSION,
            code: RejectCode::Expired,
        };
        let encoded = serde_json::to_string(&message).expect("serialize");
        let decoded: SessionRejected = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, message);
    }
}
