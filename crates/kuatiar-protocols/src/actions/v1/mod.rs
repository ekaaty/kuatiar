//! @file actions/v1/mod.rs
//! @brief Wire enum and conversions for `kuatiar.actions.v1`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod cancel;
mod command;
mod envelope;
mod field_input;
mod flag_toggle;
mod selection;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use cancel::CancelDTO;
pub use command::CommandDTO;
pub use envelope::ActionEnvelope;
pub use field_input::FieldInputDTO;
pub use flag_toggle::FlagToggleDTO;
pub use selection::SelectionDTO;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ActionDTO {
    Command {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        target_id: Option<String>,
        #[serde(default)]
        args: HashMap<String, Value>,
    },
    FieldInput {
        name: String,
        value: Value,
    },
    FlagToggle {
        name: String,
        checked: bool,
    },
    Selection {
        component_id: String,
        selected_ids: Vec<String>,
    },
    Cancel {
        target_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
}

macro_rules! impl_action_conv {
    ($dto:ty, $variant:ident { $($field:ident),+ }) => {
        impl From<$dto> for ActionDTO {
            fn from(v: $dto) -> Self {
                Self::$variant { $($field: v.$field),+ }
            }
        }

        impl TryFrom<ActionDTO> for $dto {
            type Error = ActionDTO;

            fn try_from(v: ActionDTO) -> Result<Self, Self::Error> {
                match v {
                    ActionDTO::$variant { $($field),+ } => Ok(Self { $($field),+ }),
                    other => Err(other),
                }
            }
        }
    };
}

impl_action_conv!(
    CommandDTO,
    Command {
        name,
        target_id,
        args
    }
);
impl_action_conv!(FieldInputDTO, FieldInput { name, value });
impl_action_conv!(FlagToggleDTO, FlagToggle { name, checked });
impl_action_conv!(
    SelectionDTO,
    Selection {
        component_id,
        selected_ids
    }
);
impl_action_conv!(CancelDTO, Cancel { target_id, reason });
