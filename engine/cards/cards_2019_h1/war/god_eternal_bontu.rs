// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Eternal Bontu {3}{B}{B}
//! Legendary Creature — Zombie God, 5/6
//!
//! Menace
//! When God-Eternal Bontu enters, sacrifice any number of other permanents, then draw that many
//! cards.
//! When God-Eternal Bontu dies or is put into exile from the battlefield, you may put her into her
//! owner's library third from the top.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodEternalBontu
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&sequence(&[
            choose_any_number(
                you(),
                Objects::Other(&permanents(Filter::Whose(&Players::You))),
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::DiesOrExiled,
            vellum_card::Subject::This,
        ))
        .effect(&may(
            you(),
            &put_into_library(that_card_where_it_went(), LibraryPosition::FromTop(3)),
        )),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
