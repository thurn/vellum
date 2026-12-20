//! The Input section of Settings captures keys and controller buttons and restores defaults.
//! Taking a binding from another action in the same context requires confirmation.

use app_screens::screens::settings::{BindingTarget, InputSectionState};
use kit_scene::binding::binding_for;
use kit_scene::rebinds::{Device, Rebinds};
use kit_ui::input::{Input as DeviceInput, Key, KeyCode, KeyPhase, PadButton, PadEvent};
use vellum_messages::Msg;

use super::Client;
use crate::command::Request;

impl Client {
    pub(super) fn capturing_input(&self) -> bool {
        matches!(self.features.input_section, InputSectionState::Capturing(_))
    }

    pub(super) fn binding_conflict(&self) -> bool {
        matches!(
            self.features.input_section,
            InputSectionState::Conflict { .. }
        )
    }

    /// A disconnected controller cannot complete its capture or confirm
    /// a conflict. Leave a keyboard capture alone.
    pub(super) fn cancel_controller_binding(&mut self) {
        if let InputSectionState::Capturing(target) | InputSectionState::Conflict { target, .. } =
            &self.features.input_section
            && target.device == Device::Controller
        {
            self.clear_input_section();
            self.show_screen();
        }
    }

    pub(super) fn clear_input_section(&mut self) {
        self.features.input_section = InputSectionState::Idle;
    }

    /// Pressing the same cell again confirms the proposed binding.
    /// Pressing any other cell starts a fresh capture.
    pub(super) fn press_input_cell(&mut self, action: String, device: Device) -> bool {
        let target = BindingTarget { action, device };
        if let InputSectionState::Conflict {
            target: pending,
            binding,
            ..
        } = std::mem::take(&mut self.features.input_section)
            && pending == target
        {
            self.commit_input_binding(target, &binding);
        } else {
            self.features.input_section = InputSectionState::Capturing(target);
        }
        true
    }

    /// Restores every input action's keyboard and controller defaults, saves settings, and shows
    /// a notice.
    pub(super) fn reset_input_bindings(&mut self) -> bool {
        let mut rebinds =
            Rebinds::from_overrides(&self.data().input.actions, self.settings.input.clone());
        rebinds.reset();
        self.settings.input = rebinds.into_overrides();
        self.requests
            .push_back(Request::SaveSettings(self.settings.clone()));
        self.features.input_section =
            InputSectionState::Reset(self.words().format(&Msg::screen_input_reset_notice()));
        true
    }

    /// Escape cancels capture. Only a keyboard cell can take the key,
    /// but every key is consumed while capturing.
    pub(super) fn capture_key(&mut self, key: Key) -> bool {
        let InputSectionState::Capturing(target) = &self.features.input_section else {
            return false;
        };
        if key.phase != KeyPhase::Down {
            return true;
        }
        if key.code == KeyCode::Escape {
            self.clear_input_section();
            self.show_screen();
            return true;
        }
        if target.device != Device::Keyboard {
            return true;
        }
        let Some(binding) = binding_for(&key, self.mac()) else {
            return true;
        };
        self.apply_captured_input(target.clone(), &binding);
        true
    }

    /// B cancels capture. Only a controller cell can take the button,
    /// but every navigation event is consumed while capturing.
    pub(super) fn capture_nav(&mut self, event: &DeviceInput) -> bool {
        let InputSectionState::Capturing(target) = &self.features.input_section else {
            return false;
        };
        if let DeviceInput::Pad(PadEvent::Down(button)) = *event {
            if button == PadButton::East {
                self.clear_input_section();
                self.show_screen();
                return true;
            }
            if target.device == Device::Controller {
                self.apply_captured_input(target.clone(), button.name());
            }
        }
        true
    }

    fn apply_captured_input(&mut self, target: BindingTarget, binding: &str) {
        if let Some(conflict) =
            binding_conflict(&self.rebinds(), &target, binding, self.words(), self.mac())
        {
            self.features.input_section = conflict;
        } else {
            self.commit_input_binding(target, binding);
        }
        self.show_screen();
    }

    fn commit_input_binding(&mut self, target: BindingTarget, binding: &str) {
        let mac = self.mac();
        let displaced = if self
            .data()
            .input
            .actions
            .iter()
            .any(|action| action.id == target.action)
        {
            let mut rebinds =
                Rebinds::from_overrides(&self.data().input.actions, self.settings.input.clone());
            let displaced = rebinds.bind(&target.action, target.device, binding, mac);
            self.settings.input = rebinds.into_overrides();
            displaced
        } else {
            self.clear_input_section();
            return;
        };
        self.requests
            .push_back(Request::SaveSettings(self.settings.clone()));
        let label = displaced
            .as_deref()
            .and_then(|owner| self.input_action_label(owner));
        let notice = self.words().format(
            &label
                .as_deref()
                .map_or_else(Msg::screen_input_saved, Msg::screen_input_lost),
        );
        self.features.input_section = InputSectionState::Saved {
            action: target.action,
            notice,
        };
    }

    fn input_action_label(&self, id: &str) -> Option<String> {
        self.data()
            .input
            .actions
            .iter()
            .find(|action| action.id == id)
            .map(|action| action.label.clone())
    }
}

/// Both live and replayed edits name the action that currently owns the proposed binding.
pub(super) fn binding_conflict(
    bindings: &Rebinds<'_>,
    target: &BindingTarget,
    binding: &str,
    words: &game_table::words::Words,
    mac: bool,
) -> Option<InputSectionState> {
    let action = |id: &str| bindings.actions().iter().find(|action| action.id == id);
    let context = &action(&target.action)?.context;
    let owner = bindings
        .owner(context, target.device, binding, mac)
        .filter(|owner| *owner != target.action)?;
    Some(InputSectionState::conflict(
        target.clone(),
        binding.to_owned(),
        &action(owner)?.label,
        words,
        mac,
    ))
}
