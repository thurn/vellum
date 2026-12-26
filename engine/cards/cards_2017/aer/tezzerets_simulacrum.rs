// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Simulacrum {3}
//! Artifact Creature — Golem, 2/3
//!
//! {T}: Target opponent loses 1 life. If you control a Tezzeret planeswalker, that player loses 3
//! life instead.
// End of the generated card header.
// Provisional (unread 389f9f9416eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsSimulacrum
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::opponent())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Tezzeret),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &lose_life(target_player(), 3),
            &lose_life(target_player(), 1),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
