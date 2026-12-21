//! The game screen's top-right corner buttons (gear, bug report, undo) and Propose Shortcut
//! routing.

use glam::Vec2;
use kit_base::data::profiles::SlotName;
use vellum_protocol::DecisionId;

use crate::client::Client;
use crate::command::SessionCommand;

use app_screens::screens::{self, Screen};
use kit_scene::rebinds::Device;
use kit_ui::element::{Action, floats};
use kit_ui::layout::FloatLook;
use vellum_messages::Msg;

impl Client {
    /// Shows the corner's buttons at the window's top right (`screens::corner`): the gear that
    /// opens the game menu, the bug button and undo while the open decision has an answer to
    /// take back. Settings and undo stay visible under the bug report.
    pub(in crate::client) fn show_gear(&mut self) {
        // The phone's menu button, part of its game screen, opens the game menu instead.
        let undo = self
            .undoable()
            .map(|_| Action::new(game_hud::prompts::bar::Message::Undo));
        let bug = !self.bug_open();
        let profile = self.show.table().profile();
        let at = match self.features.screen {
            Screen::Game
                if profile
                    .data()
                    .hud
                    .table
                    .contains(&kit_base::data::profiles::Piece::Gear) =>
            {
                profile
                    .slot(SlotName::Gear)
                    .map(|slot| Vec2::new(slot.rect.right(), slot.rect.y))
            }
            _ => None,
        }
        .filter(|_| self.table_shown());
        // The inspector is drawn in the foreground, above a pile viewer's cards, and reaches
        // the corner's column at the window's right edge. The corner is drawn in the same band,
        // after it, so its buttons stay on top, as Arena keeps its gear above its card browser.
        // Under a sheet, the corner stays beneath the sheet.
        let sheet = self.features.sheet.is_some();
        let bug_tip = (bug && !self.features.bug_hint.showing()).then(|| {
            let label = self
                .rebinds()
                .binding("bug_report", Device::Keyboard)
                .and_then(|binding| {
                    app_screens::screens::settings::describe_binding(
                        &self.words,
                        Device::Keyboard,
                        binding,
                        self.mac(),
                    )
                })
                .map_or_else(
                    || self.words.format(&Msg::screen_report_bug_tooltip_unbound()),
                    |key| self.words.format(&Msg::screen_report_bug_tooltip(key)),
                );
            (label, self.data().flat.tooltip)
        });
        let corner = at.map(|_| {
            let mut corner = screens::corner(&self.words, bug, bug_tip, undo);
            if !sheet {
                corner.layer_depth = kit_ui::element::LayerDepth::Foreground;
            }
            corner
        });
        self.layer.float(floats::GEAR, corner);
        if let Some(point) = at {
            self.layer.set_float_look(
                floats::GEAR,
                FloatLook {
                    point,
                    anchor: Vec2::new(1.0, 0.0),
                    ..FloatLook::default()
                },
            );
        }
    }

    /// The open decision while one of the viewer's answers can be taken back from it and no
    /// click is waiting for its answer.
    fn undoable(&self) -> Option<DecisionId> {
        let decision = self.open_decision()?;
        (decision.undo > 0
            && !self.features.prompts.browser_hidden()
            && !self.features.prompts.waiting_for_reply())
        .then_some(decision.id)
    }

    /// Takes back the viewer's latest answer, one for each press of undo or Cmd+Z, across the
    /// opponent's turns: the session undoes it and sends the views from there.
    pub(in crate::client) fn undo(&mut self) {
        if let Some(decision) = self
            .undoable()
            .and_then(|decision| self.features.prompts.begin_decision_action(decision))
        {
            self.note_bug_hint_action();
            self.commands.push_back(SessionCommand::Undo(decision));
        }
    }

    /// Takes a press on the "Shortcut" button or in the Propose Shortcut modal it opens, and
    /// sends the proposal its "Propose" makes. Returns whether the modal changed.
    pub(in crate::client) fn shortcut_message(
        &mut self,
        message: game_hud::prompts::router::ShortcutMessage,
    ) -> bool {
        use game_hud::prompts::router::{Router, ShortcutMessage};
        use vellum_protocol::protocol::Status;
        // [CR 733.2b]: the responder accepts the proposal or names the iteration where they
        // will choose differently; the proposer's "Cancel" takes the proposal back.
        let status = self.show.latest().map(|update| update.view.status.clone());
        match (message, status) {
            (
                ShortcutMessage::Accept
                | ShortcutMessage::RespondAt
                | ShortcutMessage::Iteration(_),
                Some(Status::Proposed { proposal }),
            ) => {
                let (changed, request) = self.features.prompts.respond(message, &proposal);
                if let Some(request) = request {
                    self.commands
                        .push_back(SessionCommand::RespondShortcut(request));
                }
                return changed;
            }
            (ShortcutMessage::CancelProposal, Some(Status::AwaitingResponses { proposal })) => {
                let request = Router::cancel_proposal(&proposal);
                self.commands
                    .push_back(SessionCommand::CancelProposal(request));
                return false;
            }
            (
                ShortcutMessage::Accept
                | ShortcutMessage::RespondAt
                | ShortcutMessage::Iteration(_)
                | ShortcutMessage::CancelProposal,
                _,
            ) => return false,
            _ => {}
        }
        let offers = (self.open_decision())
            .map(|decision| decision.shortcuts.clone())
            .unwrap_or_default();
        let (changed, request) = self.features.prompts.shortcut(message, &offers);
        if let Some(request) = request {
            self.note_bug_hint_action();
            self.commands.push_back(SessionCommand::Shortcut(request));
        }
        changed
    }
}
