// Generated from the card store by `just card header`: notes go below the end marker.
//! Kry Shield {2}
//! Artifact
//!
//! {2}, {T}: Prevent all damage that would be dealt this turn by target creature you control. That
//! creature gets +0/+X until end of turn, where X is its mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KryShield
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                prevent_damage(
                    Recipients::Permanents(target()),
                    Prevention::All,
                    None,
                    PreventSide::By,
                    false,
                ),
                modify(
                    target(),
                    &[Modification::plus_pt_by(
                        &Amount::Fixed(0),
                        &Amount::ManaValue(target()),
                    )],
                    Duration::EndOfTurn,
                ),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
