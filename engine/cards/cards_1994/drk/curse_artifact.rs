// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse Artifact {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant artifact
//! At the beginning of the upkeep of enchanted artifact's controller, this Aura deals 2 damage to
//! that player unless they sacrifice that artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseArtifact
    .abilities(&[
        Ability::spell().target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        )),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&unless(
            &deal_damage_to(that_player(), 2),
            that_player(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::OneOf(&Objects::AttachedTo))]),
        )),
    ])
    .card();
