// Generated from the card store by `just card header`: notes go below the end marker.
//! Resuscitate {1}{G}
//! Instant
//!
//! Until end of turn, creatures you control gain "{1}: Regenerate this creature."
// End of the generated card header.
// Provisional (unread de84e3df0dad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Resuscitate
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::activated(Cost::mana(mana("{1}"))).effect(&regenerate(this()))])
    .card();
