//! Group domain DTOs.

use serde::{Deserialize, Serialize};

/// Group data supplied by the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupUpsert {
    /// Group display name.
    pub name: String,
    /// Group color as a hex string.
    pub color: String,
    /// Whether this group is shown in chips.
    pub show_in_chips: bool,
}

/// Group details returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    /// Group primary key.
    pub id: i64,
    /// Group display name.
    pub name: String,
    /// Group color as a hex string.
    pub color: String,
    /// Stable manual order.
    pub order_index: i64,
    /// Whether this group is shown in chips.
    pub show_in_chips: bool,
    /// Creation timestamp.
    pub created_at: String,
    /// Update timestamp.
    pub updated_at: String,
}
