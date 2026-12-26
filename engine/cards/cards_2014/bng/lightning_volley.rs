// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Volley {3}{R}
//! Instant
//!
//! Until end of turn, creatures you control gain "{T}: This creature deals 1 damage to any target."
// End of the generated card header.
// Provisional (unread 974183494ef3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningVolley
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
