// Generated from the card store by `just card header`: notes go below the end marker.
//! Stir Up Trouble {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature or pay {4}.
//! Destroy target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart = CostPart::sacrifice(Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]));

pub static CARD: CardDef = Printed::StirUpTrouble
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&SACRIFICE),
        Cost::mana(mana("{4}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
