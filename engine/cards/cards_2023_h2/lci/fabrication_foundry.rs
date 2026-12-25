// Generated from the card store by `just card header`: notes go below the end marker.
//! Fabrication Foundry {1}{W}
//! Artifact
//!
//! {T}: Add {W}. Spend this mana only to cast an artifact spell or activate an ability of an
//! artifact source.
//! {2}{W}, {T}, Exile one or more other artifacts you control with total mana value X: Return
//! target artifact card with mana value X or less from your graveyard to the battlefield. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to cast an artifact spell or activate an ability of an artifact
/// source."
const FOR_ARTIFACTS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::ARTIFACT)),
    rider: None,
};

pub static CARD: CardDef = Printed::FabricationFoundry
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&FOR_ARTIFACTS),
        Ability::activated(Cost::of(
            mana("{2}{W}"),
            &[
                CostPart::TAP,
                CostPart::exile_other_with_total_mana_value_x(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ])),
            ],
        ))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            mana_value_at_most_x(),
            Filter::Whose(&Players::You),
        ])))
        .effect(&return_to_battlefield(target()))
        .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
