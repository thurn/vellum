// Generated from the card store by `just card header`: notes go below the end marker.
//! Quiet Disrepair {1}{G}
//! Enchantment — Aura
//!
//! Enchant artifact or enchantment
//! At the beginning of your upkeep, choose one —
//! • Destroy enchanted permanent.
//! • You gain 2 life.
// End of the generated card header.
// Provisional (unread 5657b9b93641, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuietDisrepair
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(&destroy(Objects::AttachedTo), &[]),
                Mode::new(&gain_life(you(), 2), &[]),
            ]),
        ),
    ])
    .card();
