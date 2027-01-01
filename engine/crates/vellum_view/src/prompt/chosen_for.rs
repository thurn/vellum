//! The instructions of a choice made for another player's spell or ability.

use vellum_engine::card::{Place, Purpose, Types};
use vellum_engine::layout::Queue;
use vellum_engine::{
    Candidates, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Seat, Zone,
};
use vellum_messages::Msg;
use vellum_protocol::prompt::PromptView;

use crate::protocol::side;

/// Words the instruction of a player's exile of one of their own permanents or cards, and where
/// [`title`] has one, in place of the title and the line under it.
pub(super) fn word<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> bool {
    // The cards and permanents lie in several zones, so the prompt is of none of them: what
    // lies out of sight is laid out in one tray with the rest.
    if d.prompt.exiles_one_of_own() {
        view.title = Msg::prompt_choose_title(1);
        view.subtitle = Msg::prompt_choose_exile_own();
        view.from = None;
        return true;
    }
    // One pick for each opponent: the title stays, and with several opponents the line under it
    // says whose this one is. The count holds their seat and is no number to show.
    if let Some(player) = d.prompt.tapped_for() {
        view.count = None;
        if obs.shown().opponents_of(d.player).sole().is_none() {
            let place = i64::try_from(side(obs, player).index()).unwrap_or(i64::MAX);
            view.subtitle = Msg::prompt_choose_for_opponent(Msg::hud_shortcut_seat(place));
        }
        return true;
    }
    let Some(title) = title(t, obs, d) else {
        return false;
    };
    view.title = title;
    view.subtitle = Msg::default();
    true
}

/// The instruction, where a player other than the controller of the resolving spell or ability
/// chooses and the printed words don't say what to do.
fn title<L: Layout>(t: &GameTable, obs: Observation<'_, L>, d: &Decision<L>) -> Option<Msg> {
    if d.prompt.purpose != Purpose::Choose {
        return None;
    }
    let owner = obs
        .resolving_controller()
        .filter(|&seat| seat != d.player)?;
    let slots: Vec<L::Slot> = match &d.candidates {
        Candidates::Objects(_) => d.object_candidates().collect(),
        // A pick that may end lists each object beside the end of the picks.
        Candidates::Options(options) => (options.iter())
            .filter_map(|&option| match option {
                Opt::Object(slot) => Some(slot),
                _ => None,
            })
            .collect(),
        Candidates::Catalog(_) | Candidates::NumberRange(_) => return None,
    };
    if slots.is_empty() {
        return None;
    }
    // Where as many may be taken as the chooser has creatures, or none, any number of them may be
    // ([CR 107.1c]: "that player may choose any positive number or zero").
    //
    // [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
    let state = obs.shown();
    let creatures = (state.battlefield().iter().copied())
        .filter(|&slot| state.controller(slot) == d.player)
        .filter(|&slot| state.types(t, slot).contains(Types::CREATURE))
        // A stack of tokens is one slot with every token in it.
        .fold(0u64, |count, slot| {
            count.saturating_add(state.multiplicity(slot))
        });
    let any_of_own = d.kind == DecisionKind::ChooseUpTo
        && creatures > 1
        && u64::from(d.prompt.most) >= creatures
        && slots.iter().all(|&slot| {
            obs.object(slot).zone() == Zone::Battlefield
                && state.controller(slot) == d.player
                && state.types(t, slot).contains(Types::CREATURE)
        });
    if any_of_own {
        return Some(Msg::prompt_choose_any_creatures());
    }
    card_to_move(obs, d, owner, &slots)
}

/// What picking a card does, where the player asked picks one of the cards in the library or
/// graveyard of the player whose spell or ability is resolving ([CR 608.2d]: "If an effect of a
/// spell or ability offers any choices ..., the player announces these while applying the
/// effect"). The printed words speak to the card's controller, so none of them are shown.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn card_to_move<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    owner: Seat,
    slots: &[L::Slot],
) -> Option<Msg> {
    let theirs = d.prompt.most == 1
        && slots.iter().all(|&slot| {
            let card = obs.object(slot);
            matches!(card.zone(), Zone::Library | Zone::Graveyard) && card.owner() == Some(owner)
        });
    match d.prompt.places[0] {
        Place::Graveyard if theirs => Some(Msg::prompt_choose_for_graveyard()),
        Place::Exile if theirs => Some(Msg::prompt_choose_for_exile()),
        _ => None,
    }
}
