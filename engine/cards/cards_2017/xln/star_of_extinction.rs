// Generated from the card store by `just card header`: notes go below the end marker.
//! Star of Extinction {5}{R}{R}
//! Sorcery
//!
//! Destroy target land. Star of Extinction deals 20 damage to each creature and each planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarOfExtinction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, land()))
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(
                    Types::CREATURE.union(Types::PLANESWALKER),
                ))),
                amount: Amount::Fixed(20),
            },
        ]))])
    .card();
