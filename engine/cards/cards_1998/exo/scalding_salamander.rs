// Generated from the card store by `just card header`: notes go below the end marker.
//! Scalding Salamander {2}{R}
//! Creature — Salamander, 2/1
//!
//! Whenever this creature attacks, you may have it deal 1 damage to each creature without flying
//! defending player controls.
// End of the generated card header.
// Provisional (unread 0a0cbc73afc8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScaldingSalamander
    .abilities(&[whenever_attacks(&may(
        you(),
        &Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::DefendingPlayer),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(1),
        },
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
