// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Marvel, Earth's Protector {3}{W}{W}
//! Legendary Creature — Human Kree Hero, 5/4
//!
//! Flash
//! Flying, lifelink
//! Power-up — {5}{W}{W}: Put a +1/+1 counter and an indestructible counter on Captain Marvel.
//! (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this
//! turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainMarvelEarthsProtector
    .keywords(
        Keywords::FLASH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{W}{W}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            add_counters(this(), CounterKind::Indestructible, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
