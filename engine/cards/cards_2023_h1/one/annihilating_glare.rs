// Generated from the card store by `just card header`: notes go below the end marker.
//! Annihilating Glare {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, pay {4} or sacrifice an artifact or creature.
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart =
    CostPart::sacrifice(Filter::Types(Types::ARTIFACT.union(Types::CREATURE)));

pub static CARD: CardDef = Printed::AnnihilatingGlare
    .additional_cost(&[CostPart::OneOf(&[
        Cost::mana(ManaCost::generic(4)),
        Cost::part(&SACRIFICE),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
