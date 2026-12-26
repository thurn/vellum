// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Awakening {2}{G}
//! Sorcery
//!
//! Until your next turn, all lands you control become 2/2 Elemental creatures with reach,
//! indestructible, and haste. They're still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_YOU_CONTROL: Objects = permanents(Filter::All(&[land(), yours()]));

pub static CARD: CardDef = Printed::SylvanAwakening
    .abilities(&[Ability::spell().effect(&modify(
        LANDS_YOU_CONTROL,
        &[
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Elemental),
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
            Modification::AddKeywords(
                Keywords::REACH
                    .union(Keywords::INDESTRUCTIBLE)
                    .union(Keywords::HASTE),
            ),
        ],
        Duration::UntilYourNextTurn,
    ))])
    .card();
