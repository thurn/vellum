//! Openings in which a player foretells a card from their hand: a card that prints foretell, for
//! what watches foretelling, changes its cost or its timing, or makes mana for it, and a card that an
//! effect gives foretell.

use vellum_card::{
    Ability, ActionSet, AlsoPays, CardDef, ManaRestriction, Modification, ObjectAbility,
};
use vellum_engine::{Seat, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1};

use super::Opening;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{names, props};

/// A creature card with foretell and no other ability but flying.
const FORETOLD: &str = names::AUGURY_RAVEN;

/// `player` holds a card with foretell and foretells it in their own turn, with `lands` lands to pay
/// for it.
pub(in crate::derive::recipe) fn opening(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    lands: usize,
    label: &str,
) -> Opening {
    let mut out = holding(def, place, player, lands, label);
    out.own_turn(player);
    out.stimuli
        .push(Stimulus::Try(Action::activate(player, FORETOLD, 0)));
    out.stimuli.push(Stimulus::Keep);
    out
}

fn holding(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    lands: usize,
    label: &str,
) -> Opening {
    let mut out = Opening::new(def, place, label);
    for _ in 0..lands {
        out.permanent(player, names::ISLAND);
    }
    out.hand(player, FORETOLD);
    out.admit(def, FORETOLD);
    out
}

/// For a change to what foretelling costs: each player foretells with three lands, so that how many
/// are tapped shows what it cost.
pub(in crate::derive::recipe) fn for_less(
    def: &'static CardDef,
    place: Place,
) -> impl Iterator<Item = Opening> {
    [P0, P1].into_iter().map(move |player| {
        let label = format!("foretell with three lands as {player}");
        opening(def, place, player, 3, &label)
    })
}

/// For a rule that lets a player foretell on any player's turn: they do so in the other player's.
pub(in crate::derive::recipe) fn on_their_turn(def: &'static CardDef, place: Place) -> Opening {
    let mut out = holding(def, place, P0, 2, "foretell on the other player's turn");
    out.own_turn(P1);
    out.stimuli.extend([
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::activate(P0, FORETOLD, 0)),
        Stimulus::Keep,
    ]);
    out
}

/// For mana that pays for foretelling: one land is too few without it. None for other mana.
pub(in crate::derive::recipe) fn with_mana(
    def: &'static CardDef,
    place: Place,
    restriction: &ManaRestriction,
) -> Option<Opening> {
    let AlsoPays::SpecialActions(actions) = restriction.also else {
        return None;
    };
    actions
        .contains(ActionSet::FORETELL)
        .then(|| opening(def, place, P0, 1, "foretell with restricted mana"))
}

/// For the foretell that a static ability of `def` gives cards in a hand
/// ([`Ability::foretell_for_less`]): a creature card that prints nothing is foretold, and cast from
/// exile on a later turn.
pub(in crate::derive) fn given_foretell_openings(
    def: &'static CardDef,
) -> impl Iterator<Item = Opening> {
    let front = def.front();
    let given = (front.abilities.iter())
        .filter_map(Ability::layer)
        .flat_map(|layer| layer.modifications)
        .any(|modification| {
            matches!(modification, Modification::GrantToCards(grant)
                if front.grants.get(grant.index()).is_some_and(Ability::is_foretell_for_less))
        });
    let card = props::GREEN_CREATURE.card;
    given
        .then(|| {
            let place = Place::Battlefield(vellum_card::FaceIx::FRONT);
            let mut out = Opening::new(
                def,
                place,
                "foretell a card given foretell and cast it later",
            );
            out.start = out.start.at(TURN - 2, P0, TurnStep::PrecombatMain);
            for _ in 0..3 {
                out.permanent(P0, names::FOREST);
            }
            out.hand(P0, card);
            out.stimuli.extend([
                Stimulus::Try(Action::Activate {
                    player: P0,
                    card,
                    ability: ObjectAbility::CardGrant(0),
                }),
                Stimulus::PassUntil(TURN, TurnStep::PrecombatMain),
                Stimulus::CastFrom(P0, card, Zone::Exile),
            ]);
            out
        })
        .into_iter()
}
