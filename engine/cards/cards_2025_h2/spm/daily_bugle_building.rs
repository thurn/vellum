// Generated from the card store by `just card header`: notes go below the end marker.
//! Daily Bugle Building
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! Smear Campaign — {1}, {T}: Target legendary creature gains menace until end of turn. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DailyBugleBuilding
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Smear Campaign")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
