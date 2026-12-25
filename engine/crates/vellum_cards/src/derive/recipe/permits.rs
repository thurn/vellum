//! Openings that use a casting permission the card grants: for a card in a graveyard, for a
//! card it exiled, and for a card it exiled in its controller's next turn.

use vellum_card::{Ability, AbilityKind, Behavior, CardDef, Duration, Effect, TargetKind};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1};

use super::{Opening, Recipe};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{names, props};

/// Permissions are created by playing the granting ability. An object set up in a zone
/// without that action has no permission to cast it from there.
pub(super) fn casting_permission(
    ability: &Ability,
    place: Place,
    abilities: &[Ability],
) -> Option<Recipe> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    if !effect.any(&|e| {
        matches!(
            e,
            Effect::GainGraveyardCast { .. }
                | Effect::PermitCast { .. }
                | Effect::PermitCastFreeFor { .. }
        )
    }) {
        return None;
    }
    let exiles = effect.any(&|e| {
        matches!(
            e,
            Effect::Exile(_) | Effect::ExileLinked(_) | Effect::ExileUntilThisLeaves(_)
        )
    });
    // "Until the end of your next turn, you may play that card": it is played in that turn.
    let next_turn = effect.any(&|e| {
        matches!(
            e,
            Effect::PermitCast {
                duration: Duration::EndOfYourNextTurn,
                ..
            } | Effect::PermitCastFreeFor {
                duration: Duration::EndOfYourNextTurn,
                ..
            }
        )
    });
    let targets_graveyard = ability
        .targets()
        .iter()
        .any(|t| t.kind == TargetKind::GraveyardCard);
    match place {
        Place::Hand if exiles && next_turn => Some(Recipe::PermitFromExileNextTurn),
        Place::Hand if exiles => Some(Recipe::PermitFromExile),
        Place::Hand
            if targets_graveyard
                && matches!(ability.kind(), AbilityKind::Spell | AbilityKind::Triggered) =>
        {
            Some(Recipe::PermitFromGraveyard(None))
        }
        Place::Battlefield(_) if targets_graveyard && ability.kind() == AbilityKind::Activated => {
            let index = abilities.iter().position(|a| std::ptr::eq(a, ability))?;
            Some(Recipe::PermitFromGraveyard(Some(u8::try_from(index).ok()?)))
        }
        _ => None,
    }
}

/// Player 0 plays the card, or activates its ability `ability`, and then casts the sorcery in
/// their graveyard.
pub(super) fn from_graveyard(def: &'static CardDef, place: Place, ability: Option<u8>) -> Opening {
    let mut out = Opening::new(def, place, "use a casting permission from the graveyard");
    let spell = props::SORCERY.card;
    let setup = &mut out.start.setup.players[P0.index()];
    setup.graveyard = Vec::leak(vec![spell]);
    setup.hand = without(setup.hand, spell);
    if let Some(index) = ability {
        let source = super::opening::source_name(def, place);
        out.stimuli
            .push(Stimulus::Try(Action::activate(P0, source, index)));
    } else {
        out.cast(def, P0, def.name);
    }
    out.stimuli
        .push(Stimulus::CastFrom(P0, spell, Zone::Graveyard));
    out
}

/// Player 0 casts the card. Without `next_turn`, the opponent then casts in their turn the
/// creature it exiled from their hand. With `next_turn`, the card exiles the creature on top
/// of player 0's library, and player 0 casts it in their next turn: a permission that ended
/// with this turn, or as their next turn or its end step began, refuses that.
pub(super) fn from_exile(def: &'static CardDef, place: Place, next_turn: bool) -> Opening {
    let spell = props::VANILLA.card;
    if next_turn {
        let mut out = Opening::new(
            def,
            place,
            "use a casting permission from exile in your next turn",
        );
        // The creature is in player 0's hand too, where a cast by its name would find it first.
        let setup = &mut out.start.setup.players[P0.index()];
        setup.library = Vec::leak([&[spell], setup.library].concat());
        setup.hand = without(setup.hand, spell);
        out.admit(def, spell);
        out.cast(def, P0, def.name);
        out.stimuli
            .push(Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain));
        out.stimuli.push(Stimulus::CastFrom(P0, spell, Zone::Exile));
        return out;
    }
    let mut out = Opening::new(def, place, "use a casting permission from exile");
    out.start.setup.players[P1.index()].hand = Vec::leak(vec![spell, names::PLAINS]);
    out.permanent(P1, names::ISLAND);
    out.permanent(P1, names::ISLAND);
    out.cast(def, P0, def.name);
    out.own_turn(P1);
    out.stimuli.push(Stimulus::CastFrom(P1, spell, Zone::Exile));
    out
}

/// `cards` without any copy of `card`.
fn without(cards: &[&'static str], card: &str) -> &'static [&'static str] {
    Vec::leak(cards.iter().copied().filter(|&c| c != card).collect())
}
