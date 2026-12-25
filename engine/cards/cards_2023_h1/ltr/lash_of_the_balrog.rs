// Generated from the card store by `just card header`: notes go below the end marker.
//! Lash of the Balrog {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or pay {4}.
//! Destroy target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart = CostPart::sacrifice(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::LashOfTheBalrog
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&SACRIFICE),
        Cost::mana(ManaCost::generic(4)),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
