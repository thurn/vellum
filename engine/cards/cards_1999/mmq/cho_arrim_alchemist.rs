// Generated from the card store by `just card header`: notes go below the end marker.
//! Cho-Arrim Alchemist {W}
//! Creature — Human Spellshaper, 1/1
//!
//! {1}{W}{W}, {T}, Discard a card: The next time a source of your choice would deal damage to you
//! this turn, prevent that damage. You gain life equal to the damage prevented this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChoArrimAlchemist
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{W}{W}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&prevent_next_from_chosen_source_then(1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Carried,
        }),
    ])
    .card();
