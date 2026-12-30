//! Game over, shown on the game screen once the game has ended: a port of the web interface's
//! `GameOver` (`ui/src/screens/GameOver.tsx`) with the rules of `.game-over` in
//! `ui/src/screens/styles/opening.css`. The table under it blurred and darkened, as the web's
//! `.table-dimmed` filter does (`ui/src/screens/styles/table.css`), a scrim over it, the result
//! in large gold capitals at the window's vertical middle, why it ended beneath it, the card that
//! ended it (when the session saw one), and a dock of "View Battlefield" over "New Game" where
//! the web's action dock stands. "View Battlefield" puts the result aside, and a "Back to"
//! button in the dock brings it back, as the web's `useResult` does.
//!
//! Like the web's dialog, the result is modal: its scrim takes every press, and nothing under it
//! takes one (`FrameBuilder::backdrop`, `Layer::press_at`).
//!
//! Not built yet: the web's small icon beside the reason.

use glam::Vec2;
use vellum_protocol::protocol::{LossReason, OutcomeView, Side, Stall, TransferView};

use super::{Inputs, Message, State};
use vellum_messages::Msg;

use game_table::words::Words;

use kit_base::tokens::{color, ratio, size, space, type_style};
use kit_frame::frame::Role;
use kit_text::text::TypeStyle;
use kit_ui::element::{
    Align, Anchor, Element, Filter, Justify, Shown, TextAlign, column, holder, text,
};
use kit_ui::input::FaceSize;
use kit_ui::widgets::screen::backdrop;
use kit_ui::widgets::{button, primary};

/// The result's title, `.game-over-title`: 72 points, bold.
const TITLE: TypeStyle = type_style::GAME_OVER_TITLE;

/// Why the game ended, `.game-over-reason`: 24 points of interface text.
const REASON: TypeStyle = type_style::GAME_OVER_REASON;

/// The result's title, as the web's `resultTitle` words it for `outcome`; none is a game that
/// was stopped.
#[must_use]
pub fn result_title(outcome: Option<&OutcomeView>) -> Msg {
    match outcome {
        None => Msg::hud_game_over_stopped(),
        Some(OutcomeView::Win {
            winner: Side::YOU, ..
        }) => Msg::hud_game_over_victory(),
        Some(OutcomeView::Win { .. }) => Msg::hud_game_over_defeat(),
        Some(OutcomeView::Draw) => Msg::hud_game_over_draw(),
        Some(OutcomeView::Stalled { .. }) => Msg::hud_game_over_stalled(),
    }
}

/// Why the game ended in a word, when it was not by damage: the web's `LOSSES` and `STALLS`.
fn reason(outcome: &OutcomeView) -> Option<Msg> {
    match outcome {
        OutcomeView::Win { reason, .. } => match reason {
            // Commander damage reuses the life loss's words until its own land.
            LossReason::Life | LossReason::CommanderDamage => None,
            LossReason::Poison => Some(Msg::hud_game_over_poison()),
            LossReason::Library => Some(Msg::hud_game_over_library()),
            LossReason::Effect => Some(Msg::hud_game_over_card_effect()),
            LossReason::Concede => Some(Msg::hud_game_over_conceded()),
        },
        OutcomeView::Draw => None,
        OutcomeView::Stalled { reason } => Some(match reason {
            Stall::DecisionsPerTurn => Msg::hud_game_over_stall_decisions(),
            Stall::Turns => Msg::hud_game_over_stall_turns(),
            Stall::StateBasedIterations => Msg::hud_game_over_stall_state_based(),
            Stall::Capacity => Msg::hud_game_over_stall_capacity(),
        }),
    }
}

/// What a game for ante changed for the viewer: a line of the cards they now own and a line of
/// those they no longer do, each only if it names a card
/// ([CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072): "At the end of the game, the
/// winner becomes the owner of all the cards in the ante zone"). A card that passed between two
/// opponents is in neither.
pub(super) fn changed_cards(words: &Words, settlement: &[TransferView]) -> Vec<String> {
    let names = |moved: fn(&TransferView) -> bool| -> Vec<String> {
        settlement
            .iter()
            .filter(|transfer| moved(transfer))
            .map(|transfer| transfer.name.clone())
            .collect()
    };
    let won = names(|transfer| transfer.to == Side::YOU);
    let lost = names(|transfer| transfer.from == Side::YOU);
    let mut lines = Vec::new();
    if !won.is_empty() {
        let msg = Msg::hud_game_over_you_win(words.list(&won));
        lines.push(words.format(&msg));
    }
    if !lost.is_empty() {
        let msg = Msg::hud_game_over_you_lose(words.list(&lost));
        lines.push(words.format(&msg));
    }
    lines
}

/// What the game screen shows once the view says the game has ended: while the result is shown,
/// one element holding the scrim, the result and its dock, which blurs and darkens everything
/// drawn under it (`Style::backdrop`); while the result is put aside, the dock with the
/// button that brings it back. The holder has no size, so that it covers nothing, and each piece
/// in it stands at its own point of the window.
#[must_use]
pub(super) fn game_over(state: &State, input: &Inputs) -> Element {
    let outcome = input.outcome.as_ref();
    let words = &input.words.0;
    if input.left {
        // The viewer lost a game that goes on: the table is theirs again once they choose to
        // keep watching.
        if state.watching {
            return holder();
        }
        return left_screen(input);
    }
    let title = heading(input, outcome);
    if input.result_intro && input.editor.is_some() {
        return result_screen(input, outcome, Vec::new());
    }
    if state.aside {
        let label = if input.editor.is_some() {
            Msg::hud_game_over_return()
        } else {
            Msg::hud_game_over_back(title)
        };
        let back = button(&words.format(&label)).on_press(Message::Shown(true));
        return dock(input, vec![back]);
    }
    if let Some(editor) = &input.editor {
        return editor.screen(input, state);
    }
    let buttons = vec![
        button(&words.format(&Msg::hud_game_over_view_battlefield()))
            .on_press(Message::Shown(false)),
        primary(&words.format(&Msg::hud_game_over_new_game())).on_press(Message::NewGame),
    ];
    result_screen(input, outcome, buttons)
}

fn heading(input: &Inputs, outcome: Option<&OutcomeView>) -> Msg {
    if input.left {
        Msg::hud_game_over_defeat()
    } else if input.match_finished && input.match_score.is_some_and(|score| score.you == 2) {
        Msg::hud_opening_match_victory()
    } else if input.match_finished && input.match_score.is_some_and(|score| score.opponent == 2) {
        Msg::hud_opening_match_defeat()
    } else {
        result_title(outcome)
    }
}

fn result_screen(input: &Inputs, outcome: Option<&OutcomeView>, buttons: Vec<Element>) -> Element {
    let mut screen = holder()
        .name("game over screen")
        .modal()
        // The web's dialog takes every press over the table, so the scrim does too.
        .child(backdrop(input.window.size).passes(false))
        .child(result(input, outcome))
        .children((!buttons.is_empty()).then(|| dock(input, buttons)));
    screen.style.filter = DIMMED.to_vec();
    screen.style.backdrop = true;
    screen.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
    screen
}

/// The defeat of a viewer who has left a game of more than two, with "Keep watching" over
/// "Leave" in the dock.
fn left_screen(input: &Inputs) -> Element {
    let words = &input.words.0;
    let buttons = vec![
        primary(&words.format(&Msg::hud_game_over_keep_watching())).on_press(Message::Watch),
        button(&words.format(&Msg::hud_game_over_leave())).on_press(Message::Leave),
    ];
    let mut screen = holder()
        .name("game over screen")
        .modal()
        .child(backdrop(input.window.size).passes(false))
        .child(result(input, None))
        .child(dock(input, buttons));
    screen.style.filter = DIMMED.to_vec();
    screen.style.backdrop = true;
    screen.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
    screen
}

/// The web's `.table-dimmed` filter: `blur(2.5px) brightness(0.68) saturate(0.85)`.
const DIMMED: [Filter; 3] = [
    Filter::Blur(size::GAME_OVER_DIM_BLUR),
    Filter::Brightness(ratio::GAME_OVER_DIM_BRIGHTNESS),
    Filter::Saturate(ratio::GAME_OVER_DIM_SATURATE),
];

/// The result's title, why the game ended, the cards that changed owner and the card that ended
/// the game, in a column at the window's middle.
fn result(input: &Inputs, outcome: Option<&OutcomeView>) -> Element {
    let layout = input.layout;
    let title_style = TypeStyle {
        size: layout.title,
        ..TITLE
    };
    let reason_style = TypeStyle {
        size: layout.reason,
        ..REASON
    };
    let words = &input.words.0;
    let title = words.format(&heading(input, outcome));
    let area = input.area;
    // "Match Victory" in large text is wider than a narrow phone, so the title wraps.
    let mut heading = text(&title)
        .style(title_style)
        .color(color::TEXT)
        .text_align(TextAlign::Center)
        .max_width(area.width - 2.0 * space::M)
        .passes(true);
    heading.text = Some(words.upper(&title));
    let culprit = outcome.and_then(|outcome| match outcome {
        OutcomeView::Win { by: Some(by), .. } if reason(outcome).is_some() => input
            .culprit
            .map(|face| culprit_card(&by.name, face, culprit_size(input), input.card)),
        _ => None,
    });
    let changed = changed_cards(words, &input.settlement);
    let mut centre = area.centre();
    // A short landscape window has no room for the names between the title and the buttons at
    // its foot, so there the group is centred in the space above the two buttons.
    if !changed.is_empty()
        && input.window.size.width > input.window.size.height
        && let Some(column) = input.column
    {
        let metrics = column.metrics;
        let buttons = 2.0 * metrics.action_height + metrics.action_gap;
        centre.y = (area.y + input.dock.bottom() - buttons - space::M) / 2.0;
    }
    let mut screen = column()
        .name("game over")
        .passes(true)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .child(heading)
        .children(
            outcome
                .and_then(reason)
                .map(|why| words.format(&why))
                .into_iter()
                .chain(input.match_score.map(|score| {
                    words.format(&Msg::hud_opening_result_score(
                        score.you.to_string(),
                        score.opponent.to_string(),
                    ))
                }))
                .chain(changed)
                .map(|words| {
                    // Several names are longer than a phone is wide, so the line wraps.
                    let mut line = text(&words)
                        .style(reason_style)
                        .color(color::TEXT)
                        .text_align(TextAlign::Center)
                        .max_width(area.width - 2.0 * space::M)
                        .passes(true);
                    line.style.margin = [layout.reason_gap, 0.0, 0.0, 0.0];
                    line
                }),
        )
        .children(culprit);
    // The flat layer's root puts a screen in its bottom right corner, so the group is anchored
    // to the window's middle instead.
    screen.anchor = Some(Anchor::Point(centre, Vec2::splat(0.5)));
    screen
}

/// The result's dock, `buttons` from the top down, where the web's action dock stands (`.dock` in
/// `ui/src/screens/styles/controls.css`): `right: 39px; bottom: 87px`, its buttons stacked
/// `--button-gap` apart and as wide as the widest, at least `--button-width`. The web's
/// `DockButtons` puts its first button at the foot, so `New Game` comes last here.
fn dock(input: &Inputs, buttons: Vec<Element>) -> Element {
    let area = input.dock;
    if let Some(layout) = input.column {
        return layout.actions_at_foot("game over buttons", buttons, area);
    }
    let mut dock = column()
        .name("game over buttons")
        .gap(space::M)
        .align_items(Align::Stretch)
        .min_width(size::BUTTON_WIDTH)
        .children(buttons);
    dock.anchor = Some(Anchor::Point(
        Vec2::new(area.right(), area.bottom()),
        Vec2::ONE,
    ));
    dock
}

/// The width of the card that ended the game and the gap above it.
fn culprit_size(input: &Inputs) -> (f32, f32) {
    let layout = input.layout;
    let width = layout
        .narrow_card
        .filter(|card| input.window.size.width < card.below)
        .map_or(layout.card, |card| card.width);
    (width, layout.card_gap)
}

/// The card that ended the game, or its ability plate.
pub(super) fn culprit_card(
    name: &str,
    face: kit_ui::input::FaceId,
    (width, gap): (f32, f32),
    card: kit_base::data::Card,
) -> Element {
    Element {
        shows: Some(Shown::Face(face, FaceSize::Full)),
        ..Element::new(Role::Region)
    }
    .name(name)
    .passes(true)
    .width(width)
    .height(width * card.height / card.width)
    .margin([gap, 0.0, 0.0, 0.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_each_for_the_cards_won_and_lost() {
        let third = Side::new(2);
        let moved = |name: &str, from, to| TransferView {
            name: name.to_owned(),
            from,
            to,
        };
        let settlement = [
            moved("Forest", Side::OPPONENT, Side::YOU),
            moved("Plains", Side::YOU, Side::OPPONENT),
            moved("Island", third, Side::OPPONENT),
            moved("Swamp", third, Side::YOU),
        ];
        let words = Words::english();
        assert_eq!(
            changed_cards(&words, &settlement),
            ["You win Forest and Swamp", "You lose Plains"]
        );
        assert!(changed_cards(&words, &settlement[2..3]).is_empty());
    }
}
