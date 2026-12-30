// Generated from the card store by `just card header`: notes go below the end marker.
//! Coin of Mastery {4}
//! Artifact
//!
//! Each creature you control enters with an additional +1/+1 counter on it for each mana from an
//! artifact source spent to cast it.
//! {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CoinOfMastery
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &creature_you_control(),
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ManaSpentFromType {
                objects: those(),
                from: Types::ARTIFACT,
            }),
        )),
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
