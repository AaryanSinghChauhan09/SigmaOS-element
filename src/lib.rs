#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ElementError {
    #[error("server URL must start with https://")]
    InvalidServerUrl,
    #[error("room ID cannot be empty")]
    EmptyRoomId,
    #[error("token must be loaded from environment, not hardcoded")]
    HardcodedToken,
    #[error("duplicate room '{0}'")]
    DuplicateRoom(String),
}

/// An Element/Matrix room configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixRoom {
    pub id: String,
    pub alias: Option<String>,
    pub encrypted: bool,
}

/// Element client configuration (tokens always from env vars).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementConfig {
    pub server_url: String,
    pub rooms: BTreeMap<String, MatrixRoom>,
    pub username: String,
}

impl ElementConfig {
    pub fn new(
        server_url: impl Into<String>,
        username: impl Into<String>,
    ) -> Result<Self, ElementError> {
        let server_url = server_url.into();
        if !server_url.starts_with("https://") {
            return Err(ElementError::InvalidServerUrl);
        }
        Ok(Self {
            server_url,
            rooms: BTreeMap::new(),
            username: username.into(),
        })
    }

    pub fn add_room(&mut self, room: MatrixRoom) -> Result<(), ElementError> {
        if room.id.trim().is_empty() {
            return Err(ElementError::EmptyRoomId);
        }
        if self.rooms.contains_key(&room.id) {
            return Err(ElementError::DuplicateRoom(room.id));
        }
        self.rooms.insert(room.id.clone(), room);
        Ok(())
    }

    /// Returns the access token from the ELEMENT_TOKEN environment variable.
    pub fn access_token_from_env() -> Option<String> {
        std::env::var("ELEMENT_TOKEN").ok()
    }

    /// Returns the homeserver URL for the /_matrix/client/v3 API.
    pub fn matrix_api_url(&self) -> String {
        format!(
            "{}/_matrix/client/v3",
            self.server_url.trim_end_matches('/')
        )
    }

    pub fn encrypted_rooms(&self) -> Vec<&MatrixRoom> {
        self.rooms.values().filter(|r| r.encrypted).collect()
    }
}

/// Validate a Matrix room alias (`#name:server`).
pub fn validate_room_alias(alias: &str) -> Result<(), ElementError> {
    if !alias.starts_with('#') {
        return Err(ElementError::EmptyRoomId);
    }
    if !alias.contains(':') {
        return Err(ElementError::EmptyRoomId);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_creation_and_api_url_aaa() {
        // Arrange
        let cfg = ElementConfig::new("https://matrix.sigmaos.org", "sigma_user").unwrap();

        // Act
        let url = cfg.matrix_api_url();

        // Assert
        assert_eq!(url, "https://matrix.sigmaos.org/_matrix/client/v3");
    }

    #[test]
    fn test_invalid_server_url_rejected_aaa() {
        // Arrange / Act
        let result = ElementConfig::new("http://insecure.example.com", "user");

        // Assert
        assert_eq!(result, Err(ElementError::InvalidServerUrl));
    }

    #[test]
    fn test_duplicate_room_rejected_aaa() {
        // Arrange
        let mut cfg = ElementConfig::new("https://matrix.sigmaos.org", "user").unwrap();
        cfg.add_room(MatrixRoom {
            id: "!abc:sigmaos.org".to_string(),
            alias: None,
            encrypted: true,
        })
        .unwrap();

        // Act
        let result = cfg.add_room(MatrixRoom {
            id: "!abc:sigmaos.org".to_string(),
            alias: None,
            encrypted: false,
        });

        // Assert
        assert_eq!(
            result,
            Err(ElementError::DuplicateRoom("!abc:sigmaos.org".to_string()))
        );
    }

    #[test]
    fn test_empty_room_id_rejected() {
        // Arrange
        let mut cfg = ElementConfig::new("https://matrix.sigmaos.org", "user").unwrap();

        // Act
        let result = cfg.add_room(MatrixRoom {
            id: "  ".to_string(),
            alias: None,
            encrypted: false,
        });

        // Assert
        assert_eq!(result, Err(ElementError::EmptyRoomId));
    }

    #[test]
    fn test_validate_room_alias_valid() {
        // Arrange / Act
        let result = validate_room_alias("#general:sigmaos.org");

        // Assert
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_room_alias_missing_hash() {
        // Arrange / Act
        let result = validate_room_alias("general:sigmaos.org");

        // Assert
        assert_eq!(result, Err(ElementError::EmptyRoomId));
    }

    #[test]
    fn test_validate_room_alias_missing_colon() {
        // Arrange / Act
        let result = validate_room_alias("#general");

        // Assert
        assert_eq!(result, Err(ElementError::EmptyRoomId));
    }

    #[test]
    fn test_encrypted_rooms_filter() {
        // Arrange
        let mut cfg = ElementConfig::new("https://matrix.sigmaos.org", "user").unwrap();
        cfg.add_room(MatrixRoom {
            id: "!enc1:sigmaos.org".to_string(),
            alias: None,
            encrypted: true,
        })
        .unwrap();
        cfg.add_room(MatrixRoom {
            id: "!plain1:sigmaos.org".to_string(),
            alias: None,
            encrypted: false,
        })
        .unwrap();
        cfg.add_room(MatrixRoom {
            id: "!enc2:sigmaos.org".to_string(),
            alias: None,
            encrypted: true,
        })
        .unwrap();

        // Act
        let encrypted = cfg.encrypted_rooms();

        // Assert
        assert_eq!(encrypted.len(), 2);
    }

    #[test]
    fn test_matrix_api_url_trailing_slash() {
        // Arrange
        let cfg = ElementConfig::new("https://matrix.sigmaos.org/", "user").unwrap();

        // Act
        let url = cfg.matrix_api_url();

        // Assert
        assert_eq!(url, "https://matrix.sigmaos.org/_matrix/client/v3");
    }

    #[test]
    fn test_room_with_alias() {
        // Arrange
        let mut cfg = ElementConfig::new("https://matrix.sigmaos.org", "user").unwrap();
        let room = MatrixRoom {
            id: "!abc:sigmaos.org".to_string(),
            alias: Some("#general:sigmaos.org".to_string()),
            encrypted: true,
        };

        // Act
        cfg.add_room(room).unwrap();
        let retrieved = cfg.rooms.get("!abc:sigmaos.org").unwrap();

        // Assert
        assert_eq!(retrieved.alias, Some("#general:sigmaos.org".to_string()));
        assert!(retrieved.encrypted);
    }
}
