//! Openings for casualty given to spells ([`vellum_card::Governed::GrantCasualty`]).
//!
//! Implements: none. Derives test positions.

use vellum_card::{CardDef, Castings, FaceIx, Filter, Governed, Types};
use vellum_scenario::{Action, P0};

use super::super::Opening;
use super::{add_lands_for, cost_partner};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::names;

/// The card types cast for a casualty given to each matching spell.
const EACH: [Types; 3] = [Types::INSTANT, Types::SORCERY, Types::CREATURE];
/// The card types cast for a casualty given to the first matching spell of a turn.
const FIRST: [Types; 4] = [
    Types::ARTIFACT,
    Types::INSTANT,
    Types::SORCERY,
    Types::CREATURE,
];

/// Player 0 casts a spell of each card type for the casualty that `what` gives beside a creature
/// with exactly the power it asks for. A cast that is not offered is skipped, so a change to the
/// types or to the number shows.
pub(super) fn openings(
    def: &'static CardDef,
    place: Place,
    what: &Governed,
    out: &mut Vec<Opening>,
) {
    let Some((_, minimum)) = what.given_casualty() else {
        return;
    };
    let types = if what.first_cast_of().is_some() {
        &FIRST[..]
    } else {
        &EACH[..]
    };
    let creature = match minimum {
        1 => names::MERFOLK_OF_THE_PEARL_TRIDENT,
        2 => names::GRIZZLY_BEARS,
        _ => names::HILL_GIANT,
    };
    for &types in types {
        let of_type = Filter::Types(types);
        let Some(card) = cost_partner(def, P0, of_type, 0) else {
            continue;
        };
        let Some(face) = crate::CARDS.get(card).map(CardDef::front) else {
            continue;
        };
        if card == creature || Castings::room(face) == 0 {
            continue;
        }
        let mut opening = Opening::new(def, place, format!("cast {card} for a given casualty"));
        add_lands_for(&mut opening, P0, card, 1);
        opening.permanent(P0, creature);
        opening.admit(def, creature);
        opening.hand(P0, card);
        opening.admit(def, card);
        opening.stimuli.push(Stimulus::Try(Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE.with_granted(face, 1),
        }));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}
