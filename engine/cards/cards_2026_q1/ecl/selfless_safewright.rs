// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Safewright {3}{G}{G}
//! Creature — Elf Warrior, 4/2
//!
//! Flash
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, choose a creature type. Other permanents you control of that type
//! gain hexproof and indestructible until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelflessSafewright
    .keywords(Keywords::CONVOKE.union(Keywords::FLASH))
    .abilities(&[when_enters(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
