//! The questions about dice that have landed: which roll to ignore, whether to change a result and
//! how, and which results to reroll.

use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Decision, GameTable, Layout, Observation, Opt};
use vellum_messages::Msg;
use vellum_protocol::prompt::{ModeOption, ModeSelection, ShapeBody};

use super::PromptView;
use crate::protocol::{Side, side};

/// The chooser of the results to reroll: each stored die is an option in its place, each press
/// toggles one, and one button answers with all of them. A die that can be chosen no more, after a
/// choice was made in part, stays in its place without an answer.
pub(super) fn show_stored<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    let Some(permanent) = d.about.min(|slot| slot) else {
        return;
    };
    let options: Vec<ModeOption> = (0..obs.shown().stored_dice(permanent).len())
        .filter_map(|place| {
            let option = Opt::Number(vellum_engine::Number::try_from_u64(place as u64)?);
            let candidate =
                (0..d.len()).find(|&i| d.candidates.option(Choice::at(i)) == Some(option));
            Some(ModeOption {
                label: crate::protocol::choice_label(t, obs, d, option)?,
                candidate: candidate.and_then(|i| u16::try_from(i).ok()),
                additional_cost: None,
                name: None,
                pawprints: None,
                token_printing: None,
                player: None,
                face_down: false,
                sticker: None,
            })
        })
        .collect();
    let open = options.iter().filter(|option| option.candidate.is_some());
    view.body = ShapeBody::Mode {
        about: view.about.clone(),
        piles: Vec::new(),
        selection: Some(ModeSelection {
            remaining: u8::try_from(open.count()).unwrap_or(u8::MAX),
            repeat: false,
            picked: vec![0; options.len()],
            options,
            spree: None,
            shared: None,
            range: true,
            optional: true,
            budget: None,
        }),
        displays: Vec::new(),
    };
}

/// Whether a question of `purpose` offers a result to change and a Decline.
pub(crate) fn may_change(purpose: Purpose) -> bool {
    matches!(purpose, Purpose::AdjustDie | Purpose::ExchangeDie)
}

/// Whether the chooser of `purpose` lists rolls or what to do with one.
pub(crate) fn lists(purpose: Purpose) -> bool {
    may_change(purpose)
        || matches!(
            purpose,
            Purpose::IgnoreDie
                | Purpose::DieDirection
                | Purpose::RerollDice
                | Purpose::RerollStoredDice
                | Purpose::ExchangeBaseStat
        )
}

/// "Choose one of your opponent's rolls to ignore." The player who chooses need not be the one who
/// rolled.
pub(super) fn word<L: Layout>(view: &mut PromptView, obs: Observation<'_, L>, d: &Decision<L>) {
    let Some(roller) = d.prompt.die_roller() else {
        return;
    };
    view.subtitle = match side(obs, roller) {
        Side::YOU => Msg::prompt_ignore_die_yours(),
        _ if obs.shown().seated().count() == 2 => Msg::prompt_ignore_die_opponent(),
        other => {
            let seat = i64::try_from(other.index()).unwrap_or(i64::MAX);
            Msg::prompt_ignore_die_player(Msg::hud_shortcut_seat(seat))
        }
    };
}
