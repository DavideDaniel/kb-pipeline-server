use serde::Serialize;
use thiserror::Error;

use super::ItemState;

/// Error codes for structured error responses
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// Item not found
    ItemNotFound,
    /// Invalid state transition attempted
    InvalidStateTransition,
    /// Quality gate requirements not met
    QualityGateFailed,
    /// Source not found
    SourceNotFound,
    /// File not found
    FileNotFound,
    /// File operation not allowed (wrong folder for state)
    FileOperationNotAllowed,
    /// Invalid input parameters
    InvalidInput,
    /// Database error
    DatabaseError,
    /// Configuration error
    ConfigError,
    /// IO error
    IoError,
    /// Item is already assigned to someone else
    ItemAlreadyAssigned,
}

/// Domain-level errors with structured information
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Item not found: {id}")]
    ItemNotFound { id: String },

    #[error("Invalid state transition from {from} to {to}")]
    InvalidStateTransition {
        from: ItemState,
        to: ItemState,
        allowed: Vec<ItemState>,
    },

    #[error("Quality gate failed: {reason}")]
    QualityGateFailed {
        gate: String,
        reason: String,
        details: Vec<String>,
    },

    #[error("Source not found: {id}")]
    SourceNotFound { id: i64 },

    #[error("File not found: {path}")]
    FileNotFound { path: String },

    #[error("File operation not allowed: {reason}")]
    FileOperationNotAllowed {
        operation: String,
        folder: String,
        state: ItemState,
        reason: String,
    },

    #[error("Invalid input: {message}")]
    InvalidInput { field: String, message: String },

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {message}")]
    Config { message: String },

    #[error("Item {id} is already assigned to {assigned_to}")]
    ItemAlreadyAssigned { id: String, assigned_to: String },
}

impl DomainError {
    /// Get the error code for this error
    pub fn code(&self) -> ErrorCode {
        match self {
            DomainError::ItemNotFound { .. } => ErrorCode::ItemNotFound,
            DomainError::InvalidStateTransition { .. } => ErrorCode::InvalidStateTransition,
            DomainError::QualityGateFailed { .. } => ErrorCode::QualityGateFailed,
            DomainError::SourceNotFound { .. } => ErrorCode::SourceNotFound,
            DomainError::FileNotFound { .. } => ErrorCode::FileNotFound,
            DomainError::FileOperationNotAllowed { .. } => ErrorCode::FileOperationNotAllowed,
            DomainError::InvalidInput { .. } => ErrorCode::InvalidInput,
            DomainError::Database(_) => ErrorCode::DatabaseError,
            DomainError::Io(_) => ErrorCode::IoError,
            DomainError::Config { .. } => ErrorCode::ConfigError,
            DomainError::ItemAlreadyAssigned { .. } => ErrorCode::ItemAlreadyAssigned,
        }
    }

    /// Convert to a structured error response for MCP
    pub fn to_error_response(&self) -> ErrorResponse {
        ErrorResponse {
            code: self.code(),
            message: self.to_string(),
            details: self.details(),
        }
    }

    /// Get additional details about the error
    fn details(&self) -> Option<serde_json::Value> {
        match self {
            DomainError::InvalidStateTransition { from, to, allowed } => {
                Some(serde_json::json!({
                    "from_state": from.as_str(),
                    "to_state": to.as_str(),
                    "allowed_transitions": allowed.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
                }))
            }
            DomainError::QualityGateFailed {
                gate,
                reason,
                details,
            } => Some(serde_json::json!({
                "gate": gate,
                "reason": reason,
                "failed_checks": details,
            })),
            DomainError::FileOperationNotAllowed {
                operation,
                folder,
                state,
                reason,
            } => Some(serde_json::json!({
                "operation": operation,
                "folder": folder,
                "current_state": state.as_str(),
                "reason": reason,
            })),
            _ => None,
        }
    }
}

/// Structured error response for MCP
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub code: ErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}
