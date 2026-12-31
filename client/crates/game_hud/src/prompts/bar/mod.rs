//! The prompt bar and the buttons the game offers outside of a shape's controls.

mod browser;
mod graveyards;
mod heading;
mod owners;
mod proposal;
mod question;
mod respond;
mod shortcut;
mod title;
mod view;

use kit_scene::{Context, Feature};
use kit_ui::element::{Element, holder};
use vellum_protocol::prompt::ButtonId;

use super::feature::{Command, Details, Inputs, ViewKey};
use super::has_browser;

pub use graveyards::ZONE_TABS;
pub(super) use heading::front_of_stack;
pub use kit_ui::widgets::{captioned, captioned_dock, dock_sized};
pub use proposal::modal as shortcut_modal;
pub(super) use proposal::side_name;
pub use question::{back_row, back_row_with};
pub use title::title;
pub use view::{OPPONENTS_TURN, draws_phase, turn_action};
pub(super) use {
    heading::{action_button, fit_heading_above_opponent, stops_top},
    question::subtitle,
};

/// The name of the bar's container, which holds the prompt's pill, title and buttons.
pub const NAME: &str = "prompt";

/// The name of the dock, the row of the button a prompt puts forward and the one that passes
/// on beside it.
pub const DOCK: &str = "dock";

/// The extra controls a prompt adds to the bar and their estimated size in logical points.
pub(super) struct Controls {
    pub element: Element,
    pub size: (f32, f32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    Button(ButtonId),
    Undo,
    ToggleBrowser,
    /// A press on the "Shortcut" button or in the Propose Shortcut modal it opens.
    Shortcut(super::router::ShortcutMessage),
}

pub struct PromptBar;

impl Feature for PromptBar {
    const SOURCE: &'static str = file!();

    type State = ();
    type Message = Message;
    type Inputs<'a> = Inputs<'a>;
    type ViewKey = ViewKey;
    type Command = Command;
    type Request = std::convert::Infallible;

    fn update(
        (): &mut (),
        message: &Message,
        context: &mut Context<'_, Command, Self::Request>,
    ) -> bool {
        context.command(match *message {
            Message::Button(ButtonId::Back) | Message::Undo => Command::Undo,
            Message::Button(button) => {
                Command::Click(vellum_protocol::prompt::Click::Button { button })
            }
            Message::ToggleBrowser => Command::ToggleBrowser,
            Message::Shortcut(offer) => Command::Shortcut(offer),
        });
        false
    }

    fn view_key((): &(), inputs: &Inputs<'_>) -> ViewKey {
        let view = inputs.hud.view;
        let (candidates, cancellable) = super::candidates::bar_details(&inputs.hud);
        let details = Details::Bar {
            attack_target: title::attack_target(&inputs.hud),
            browser_hidden: inputs.hud.browser_hidden,
            acting_for: view.is_some_and(acting_for),
            opponent_acts: view.is_some_and(|view| opponent_acts(view) || awaiting(view)),
            waiting_for: view.and_then(|view| view.waiting_for),
            vote_for: view.and_then(|view| view.vote_for),
            joined_total: view.and_then(|view| view.joined_total),
            public_piles: super::split::public_piles(&inputs.hud),
            pregame: view.is_some_and(|view| view.turn.number == 0),
            shared: view.map(|view| view.shared.is_some()),
            turn: view.map(|view| (view.turn.active, view.turn.step)),
            in_hand: (view.zip(inputs.hud.prompt))
                .is_some_and(|(view, prompt)| heading::picks_in_hand(prompt, view)),
            mode_faces: inputs
                .hud
                .prompt
                .and_then(|prompt| {
                    let selection = super::modal_selection(prompt)?;
                    Some(super::mode::modal_faces(prompt, selection, &inputs.hud))
                })
                .unwrap_or_default(),
            candidates,
            cancellable,
            stops_right: question::stops_right(inputs.hud.profile, inputs.hud.your_counters_right),
            back_row_right: inputs.hud.back_row_right,
            log_open: inputs.hud.log_open,
            shortcut: (inputs.hud.prompt).and_then(|prompt| shortcut::label(prompt, &inputs.hud)),
        };
        ViewKey::new(inputs, details)
    }

    fn view((): &(), inputs: Inputs<'_>) -> Element {
        let hud = &inputs.hud;
        if let Some(prompt) = hud.prompt {
            if hud.browser_hidden {
                browser::battlefield(prompt, hud).children(super::split::public_plates(hud))
            } else {
                // The question keeps clear of these buttons, so their box is registered first.
                if has_browser(prompt)
                    && let Some(scene) = hud.placement_scene
                    && let Some(slot) = browser::place(prompt, hud)
                {
                    scene.register_prompt_toggle(slot);
                }
                view::bar(prompt, hud, super::number::stepper(prompt, hud))
                    .children(browser::toggle(prompt, hud))
                    .children(graveyards::tabs(prompt, hud))
                    .children(owners::boxes(prompt, hud))
            }
        } else {
            view::waiting(hud)
                .unwrap_or_else(holder)
                .children(super::split::public_plates(hud))
        }
    }
}

/// The bar has a view while the player can answer or the opponent acts.
#[must_use]
pub fn appears(input: &crate::hud::HudIn<'_>) -> bool {
    input.prompt.is_some()
        || input
            .view
            .is_some_and(|view| opponent_acts(view) || awaiting(view))
}

/// Whether the viewer's shortcut proposal waits for the other players, as the bar's "Waiting for
/// opponents" says.
fn awaiting(view: &vellum_protocol::PlayerView) -> bool {
    matches!(
        view.status,
        vellum_protocol::protocol::Status::AwaitingResponses { .. }
    )
}

pub(crate) fn opponent_acts(view: &vellum_protocol::PlayerView) -> bool {
    match view.status {
        vellum_protocol::protocol::Status::Thinking
        | vellum_protocol::protocol::Status::WaitingForHuman => true,
        vellum_protocol::protocol::Status::Playing => {
            view.turn.active == vellum_protocol::protocol::Side::OPPONENT
        }
        _ => false,
    }
}

pub(super) fn acting_for(view: &vellum_protocol::PlayerView) -> bool {
    matches!(&view.status, vellum_protocol::protocol::Status::Deciding { decision } if decision.acting_for.is_some())
}
