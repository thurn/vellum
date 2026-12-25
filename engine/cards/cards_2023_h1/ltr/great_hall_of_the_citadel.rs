// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Hall of the Citadel
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast legendary
//! spells.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatHallOfTheCitadel
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                2,
            )],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Supertypes(Supertypes::LEGENDARY),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
