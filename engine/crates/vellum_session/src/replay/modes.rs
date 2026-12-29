//! The mode assigns the decks once. Replays use the lists and setup steps it produced.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use vellum_module::ModuleId;
use vellum_protocol::{COMMANDER_FORMAT, CONSTRUCTED_MODE, DANDAN_MODE, SelectedMode};

use super::{FORMAT_VERSION, Msg, ReplayFile, SessionError, format_name};

/// Version one supports one setup module per game. Constructed needs none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SavedModule {
    pub id: String,
    pub save_version: u32,
    pub options: BTreeMap<String, String>,
}

impl SavedModule {
    pub(crate) fn for_mode(id: &str) -> Vec<Self> {
        if id == CONSTRUCTED_MODE {
            return Vec::new();
        }
        vec![Self {
            id: id.to_owned(),
            save_version: 1,
            options: BTreeMap::new(),
        }]
    }
}

impl ReplayFile {
    pub(crate) fn select_mode(&mut self, selected: &SelectedMode) -> Result<(), SessionError> {
        self.mode_id.clone_from(&selected.id);
        self.modules = SavedModule::for_mode(&selected.id);
        if let [module] = self.modules.as_mut_slice() {
            module.options.clone_from(&selected.options);
            if let Some(info) = &selected.module {
                module.save_version = info.save_version;
            }
        }
        self.check_mode()
    }

    pub(crate) fn check_mode(&self) -> Result<(), SessionError> {
        if self.format_version > FORMAT_VERSION {
            return Err(SessionError::NewerFormat {
                found: self.format_version.into(),
                supported: FORMAT_VERSION.into(),
            });
        }
        for step in &self.setup {
            step.checked_seat(self.decks.len())
                .map_err(|reason| SessionError::BadReplay { reason })?;
        }
        let id = self.mode_id.as_str();
        let rules = format_name::id(self.format);
        let supported = match id {
            CONSTRUCTED_MODE => self.modules.is_empty() && rules == Some(id),
            _ => {
                matches!(self.modules.as_slice(), [module]
                if module.id == id && module.save_version == 1)
                    && ModuleId::parse(id).is_ok()
                    && rules.is_some()
                    && (!matches!(id, COMMANDER_FORMAT | DANDAN_MODE) || rules == Some(id))
            }
        };
        if !supported {
            return Err(SessionError::BadReplay {
                reason: Msg::error_cause(format!(
                    "unsupported replay mode or module version for {id:?}"
                )),
            });
        }
        Ok(())
    }
}
