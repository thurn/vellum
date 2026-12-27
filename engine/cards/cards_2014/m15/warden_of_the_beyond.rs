// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of the Beyond {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! This creature gets +2/+2 as long as an opponent owns a card in exile.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfTheBeyond
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Exile,
                filter: Filter::Owned(&Players::EachOpponent),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
