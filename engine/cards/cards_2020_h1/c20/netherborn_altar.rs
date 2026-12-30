// Generated from the card store by `just card header`: notes go below the end marker.
//! Netherborn Altar {1}{B}
//! Artifact
//!
//! {T}, Put a soul counter on this artifact: Put your commander into your hand from the command
//! zone. Then you lose 3 life for each soul counter on this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SOULS: Amount = Amount::Counters(Objects::This, CounterKind::Soul);

pub static CARD: CardDef = Printed::NetherbornAltar
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::put_on_this(CounterKind::Soul, 1),
    ]))
    .effect(&sequence(&[
        PUT_YOUR_COMMANDER_INTO_YOUR_HAND,
        Effect::LoseLife {
            player: Players::You,
            amount: Amount::Times(3, &SOULS),
        },
    ]))])
    .card();
