// Generated from the card store by `just card header`: notes go below the end marker.
//! You Find a Cursed Idol {1}{G}
//! Sorcery
//!
//! Choose one —
//! • Smash It — Destroy target artifact.
//! • Lift the Curse — Destroy target enchantment.
//! • Steal Its Eyes — Create a Treasure token and venture into the dungeon. (Enter the first room
//! or advance to the next room.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::YouFindACursedIdol
    .abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
            )
            .costed(ManaCost::NONE, Some("Smash It")),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
            )
            .costed(ManaCost::NONE, Some("Lift the Curse")),
            Mode::new(
                &sequence(&[create_tokens(you(), &TREASURE, 1), venture(you())]),
                &[],
            )
            .costed(ManaCost::NONE, Some("Steal Its Eyes")),
    ]))])
    .card()
    .creating(&[
        &TREASURE,
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
