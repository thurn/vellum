//! The responder modal: an Amethyst card over the table, as the Propose Shortcut modal's, that
//! opens while another player's shortcut asks the viewer to answer (`Status::Proposed`).
//! [CR 733.2b]: "Each other player, in turn order starting after the player who suggested the
//! shortcut, may either accept the proposed sequence, or shorten it by naming a place where they
//! will make a game choice that's different than what's been proposed."
//!
//! It shows the card, what one iteration does, how many iterations and the alternatives the
//! proposer chose. Its footer holds "Accept" and "Respond at", with a stepper in the body for
//! the iteration, from 1 to the count. It has no close button: it cannot be dismissed without
//! answering.
//!
//! [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b

use kit_base::data::profiles::SizeClass;
use kit_base::tokens::{color, space, type_style};
use kit_ui::element::{Align, Element, LayerDepth, column, text};
use kit_ui::widgets::amethyst::Card;
use vellum_messages::Msg;
use vellum_protocol::multiplayer::SeatPlayer;
use vellum_protocol::protocol::ProposalView;

use super::proposal::{heading, press, stepper};
use crate::hud::HudIn;
use crate::prompts::router::{ShortcutMessage, UNBOUNDED};

/// The name of the card's root, which the client's tests know it by.
pub const NAME: &str = "respond shortcut";

/// The modal for `proposal`, another player's shortcut.
#[must_use]
pub(super) fn modal(proposal: &ProposalView, input: &HudIn) -> Element {
    let words = input.words;
    let card = Card::fit(
        input.window,
        input.profile.size_class() == SizeClass::Compact,
    );
    let at = (input.responding)
        .filter(|responding| responding.proposal == proposal.proposal)
        .map_or(1, |responding| responding.at);
    let count = proposal.count.map_or_else(
        || words.format(&Msg::hud_shortcut_until_they_win()),
        |count| words.format(&Msg::hud_shortcut_count(i64::from(count))),
    );
    let summary = column()
        .gap(space::S)
        .child(heading(&proposal.card))
        .children((!proposal.summary.is_empty()).then(|| {
            text(&proposal.summary)
                .style(type_style::AMETHYST_HELP)
                .color(color::AMETHYST_SILVER)
                .shrink(0.0)
        }))
        .child(heading(&count))
        .children(proposal.picks.iter().map(|pick| heading(pick)));
    let body = card
        .body()
        .gap(space::M)
        .child(summary)
        .child(
            column()
                .gap(space::S)
                .align_items(Align::Center)
                .child(heading(&words.format(&Msg::hud_shortcut_respond_at_label())))
                .child(stepper(
                    at,
                    proposal.count.unwrap_or(UNBOUNDED).max(1),
                    input,
                    ShortcutMessage::Iteration,
                )),
        );
    let footer = card.footer([
        card.button(&words.format(&Msg::hud_shortcut_accept()))
            .on_press(press(ShortcutMessage::Accept)),
        card.button(&words.format(&Msg::hud_shortcut_respond_at()))
            .on_press(press(ShortcutMessage::RespondAt)),
    ]);
    let title = words.format(&Msg::hud_shortcut_responder_title(&*proposer(proposal, input)));
    let mut root = card
        .assemble_named(NAME, card.header_titled(&title), body, Some(footer))
        .background(color::BACKDROP)
        .modal()
        .holds_focus();
    root.layer_depth = LayerDepth::Foreground;
    root
}

/// The proposer's name for the title: a person's own name, or "Opponent" for a seat the AI plays.
fn proposer(proposal: &ProposalView, input: &HudIn) -> String {
    match &proposal.proposer.player {
        SeatPlayer::Host { name } | SeatPlayer::Guest { name } => name.clone(),
        SeatPlayer::Open | SeatPlayer::Agent => input.words.format(&Msg::hud_shortcut_opponent()),
    }
}
