// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch's Clinic
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Target commander gains lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchsClinic
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Commander))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
