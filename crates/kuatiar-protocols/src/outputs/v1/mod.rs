//! @file outputs/v1/mod.rs
//! @brief Wire enum and conversions for `kuatiar.outputs.v1`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod alert;
mod badge;
mod code;
mod envelope;
mod flow;
mod list;
mod progress;
mod property_list;
mod quote;
mod raw_data;
mod state;
mod status;
mod table;
mod text;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::common::{default_highlight, default_level, default_max, default_true};
use crate::tokens::SemanticToken;

pub use alert::{AlertDTO, AlertKind};
pub use badge::BadgeDTO;
pub use code::CodeDTO;
pub use envelope::OutputEnvelope;
pub use flow::{FlowDTO, FlowEdge, FlowNode};
pub use list::{ListDTO, ListEntry};
pub use progress::{ProgressDTO, ProgressRole};
pub use property_list::{PropertyEntry, PropertyListDTO};
pub use quote::QuoteDTO;
pub use raw_data::RawDataDTO;
pub use state::{StateDTO, StateScope};
pub use status::{StatusDTO, StatusKind};
pub use table::{ColAlign, ColumnSpec, TableDTO};
pub use text::{TextDTO, TextRole};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum OutputDTO {
    Text {
        text: String,
        #[serde(default)]
        role: TextRole,
        #[serde(default)]
        level: isize,
        #[serde(skip_serializing_if = "Option::is_none")]
        token: Option<SemanticToken>,
        #[serde(default)]
        uppercase: bool,
    },
    Quote {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        citation: Option<String>,
        #[serde(default = "default_level")]
        level: usize,
    },
    Code {
        code: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        language: Option<String>,
        #[serde(default)]
        line_numbers: bool,
        #[serde(default = "default_level")]
        level: usize,
    },
    Badge {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
        #[serde(default)]
        token: SemanticToken,
    },
    Status {
        kind: StatusKind,
        message: String,
        #[serde(default = "default_level")]
        level: usize,
        #[serde(default)]
        stderr: bool,
    },
    Alert {
        kind: AlertKind,
        #[serde(skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        text: String,
        #[serde(default)]
        compact: bool,
        #[serde(default)]
        stderr: bool,
    },
    Progress {
        #[serde(default, skip_serializing_if = "ProgressRole::is_default")]
        role: ProgressRole,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<f64>,
        #[serde(default = "default_max")]
        max: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        percent: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        #[serde(default = "default_highlight")]
        token: SemanticToken,
    },
    PropertyList {
        entries: Vec<PropertyEntry>,
        #[serde(default = "default_level")]
        level: usize,
    },
    List {
        #[serde(default)]
        ordered: bool,
        items: Vec<ListEntry>,
        #[serde(default = "default_level")]
        level: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        symbol: Option<String>,
    },
    Table {
        #[serde(default)]
        title: String,
        headers: Vec<ColumnSpec>,
        rows: Vec<Vec<String>>,
    },
    Flow {
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<String>,
        nodes: Vec<FlowNode>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        edges: Vec<FlowEdge>,
    },
    #[serde(alias = "json")]
    RawData { payload: Value },
    State {
        #[serde(default)]
        scope: StateScope,
        #[serde(default = "default_true")]
        merge: bool,
        vars: HashMap<String, Value>,
    },
}

macro_rules! impl_output_conv {
    ($dto:ty, $variant:ident { $($field:ident),+ }) => {
        impl From<$dto> for OutputDTO {
            fn from(v: $dto) -> Self {
                Self::$variant { $($field: v.$field),+ }
            }
        }

        impl TryFrom<OutputDTO> for $dto {
            type Error = OutputDTO;

            fn try_from(v: OutputDTO) -> Result<Self, Self::Error> {
                match v {
                    OutputDTO::$variant { $($field),+ } => Ok(Self { $($field),+ }),
                    other => Err(other),
                }
            }
        }
    };
}

impl_output_conv!(
    TextDTO,
    Text {
        text,
        role,
        level,
        token,
        uppercase
    }
);
impl_output_conv!(
    QuoteDTO,
    Quote {
        text,
        citation,
        level
    }
);
impl_output_conv!(
    CodeDTO,
    Code {
        code,
        language,
        line_numbers,
        level
    }
);
impl_output_conv!(BadgeDTO, Badge { text, icon, token });
impl_output_conv!(
    StatusDTO,
    Status {
        kind,
        message,
        level,
        stderr
    }
);
impl_output_conv!(
    AlertDTO,
    Alert {
        kind,
        title,
        text,
        compact,
        stderr
    }
);
impl_output_conv!(
    ProgressDTO,
    Progress {
        role,
        value,
        max,
        percent,
        label,
        token
    }
);
impl_output_conv!(PropertyListDTO, PropertyList { entries, level });
impl_output_conv!(
    ListDTO,
    List {
        ordered,
        items,
        level,
        symbol
    }
);
impl_output_conv!(
    TableDTO,
    Table {
        title,
        headers,
        rows
    }
);
impl_output_conv!(
    FlowDTO,
    Flow {
        label,
        nodes,
        edges
    }
);
impl_output_conv!(RawDataDTO, RawData { payload });
impl_output_conv!(StateDTO, State { scope, merge, vars });
