// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridescent Vinelasher {B}
//! Creature — Lizard Assassin, 1/2
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Landfall — Whenever a land you control enters, this creature deals 1 damage to target opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::IridescentVinelasher
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&LAND_ENTERS)
            .landfall()
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
    ])
    .casting(&[CastingOption::Offspring(ManaCost::generic(2))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
