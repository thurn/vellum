// Generated from the card store by `just card header`: notes go below the end marker.
//! Vesuvan Duplimancy {3}{U}
//! Enchantment
//!
//! Whenever you cast a spell that targets only a single artifact or creature you control, create a
//! token that's a copy of that artifact or creature, except it's not legendary.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever you cast a spell that targets only a single artifact or creature you control".
const AIMED_AT_YOURS: Trigger = Trigger::casts(
    Players::You,
    Filter::Targets {
        what: &Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
        }),
        only: true,
    },
);

pub static CARD: CardDef = Printed::VesuvanDuplimancy
    .abilities(&[
        Ability::triggered(&AIMED_AT_YOURS).effect(&create_copy_except(
            you(),
            Objects::TriggeringSpellTarget,
            ExceptIx::new(0),
        )),
    ])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
