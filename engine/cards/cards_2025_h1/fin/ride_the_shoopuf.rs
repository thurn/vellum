// Generated from the card store by `just card header`: notes go below the end marker.
//! Ride the Shoopuf {1}{G}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you
//! control.
//! {5}{G}{G}: This enchantment becomes a 7/7 Beast creature in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RideTheShoopuf
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{5}{G}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(7)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Beast),
            ],
            Duration::Indefinite,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
