// Generated from the card store by `just card header`: notes go below the end marker.
//! Ageless Sentinels {3}{W}
//! Creature — Wall, 4/4
//!
//! Defender (This creature can't attack.)
//! Flying
//! When this creature blocks, it becomes a Bird Giant, and it loses defender. (It's no longer a
//! Wall. This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgelessSentinels
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&sequence(&[
        modify(
            this(),
            &[
                Modification::SetSubtype(Subtype::Bird),
                Modification::AddSubtype(Subtype::Giant),
            ],
            Duration::Indefinite,
        ),
        modify(
            this(),
            &[Modification::LoseKeywords(Keywords::DEFENDER)],
            Duration::Indefinite,
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
