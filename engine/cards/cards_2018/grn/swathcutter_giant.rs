// Generated from the card store by `just card header`: notes go below the end marker.
//! Swathcutter Giant {4}{R}{W}
//! Creature — Giant Soldier, 5/5
//!
//! Vigilance
//! Whenever this creature attacks, it deals 1 damage to each creature defending player controls.
// End of the generated card header.
// Provisional (unread 92edc8743d46, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwathcutterGiant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[whenever_attacks(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::DefendingPlayer),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
