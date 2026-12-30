// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulblade Renewer {4}{G}
//! Creature — Elf Warrior, 2/2
//!
//! Partner with Soulblade Corrupter (When this creature enters, target player may put Soulblade
//! Corrupter into their hand from their library, then shuffle.)
//! When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target
//! creatures.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulbladeRenewer
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Soulblade Corrupter")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Soulblade Corrupter"),
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
