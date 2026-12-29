// Generated from the card store by `just card header`: notes go below the end marker.
//! Lys Alana Dignitary {1}{G}
//! Creature — Elf Advisor, 2/3
//!
//! As an additional cost to cast this spell, behold an Elf or pay {2}. (To behold an Elf, choose an
//! Elf you control or reveal an Elf card from your hand.)
//! {T}: Add {G}{G}. Activate only if there is an Elf card in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LysAlanaDignitary
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::behold(&Filter::Subtype(Subtype::Elf))]),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2)).only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Elf),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
