// Generated from the card store by `just card header`: notes go below the end marker.
//! Weapon Surge {R}
//! Instant
//!
//! Target creature you control gets +1/+0 and gains first strike until end of turn.
//! Overload {1}{R} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::WeaponSurge
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::spell().effect(&modify(
            permanents(FILTER),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::overload(mana("{1}{R}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
