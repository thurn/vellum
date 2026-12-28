// Generated from the card store by `just card header`: notes go below the end marker.
//! Jodah's Avenger {5}{U}
//! Creature — Shapeshifter, 4/4
//!
//! {0}: Until end of turn, this creature gets -1/-1 and gains your choice of double strike,
//! protection from red, vigilance, or shadow. (A creature with shadow can block or be blocked by
//! only creatures with shadow.)
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JodahsAvenger
    .abilities(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&sequence(&[
            modify(
                this(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            modify_by_choice(
                this(),
                &[
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                    Modification::AddProtection(Protection::Colors(Colors::RED)),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddKeywords(Keywords::SHADOW),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
