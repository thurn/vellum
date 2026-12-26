// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutual Destruction {B}
//! Sorcery
//!
//! This spell has flash as long as you control a permanent with flash.
//! As an additional cost to cast this spell, sacrifice a creature.
//! Destroy target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FLASH_PERMANENTS: Objects = permanents(Filter::All(&[
    Filter::Keywords(Keywords::FLASH),
    yours(),
]));
static WITH_FLASH: Condition = exists(&FLASH_PERMANENTS);

pub static CARD: CardDef = Printed::MutualDestruction
    .flash_if(&WITH_FLASH)
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
