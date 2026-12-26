// Generated from the card store by `just card header`: notes go below the end marker.
//! Slinn Voda, the Rising Deep {6}{U}{U}
//! Legendary Creature — Leviathan, 8/8
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! When Slinn Voda enters, if it was kicked, return all creatures to their owners' hands except for
//! Merfolk, Krakens, Leviathans, Octopuses, and Serpents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlinnVodaTheRisingDeep
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Merfolk)),
            Filter::Not(&Filter::Subtype(Subtype::Kraken)),
            Filter::Not(&Filter::Subtype(Subtype::Leviathan)),
            Filter::Not(&Filter::Subtype(Subtype::Octopus)),
            Filter::Not(&Filter::Subtype(Subtype::Serpent)),
        ]))))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
