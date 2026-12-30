// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda's Vanguard {4}{W}
//! Creature — Angel, 3/3
//!
//! Flash
//! Flying
//! Whenever this creature enters or attacks, choose any number of creatures with different powers.
//! Those creatures gain double strike until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Quality;

static DOUBLE_STRIKE_FOR_DIFFERENT_POWERS: Effect = sequence(&[
    choose_distinct(
        you(),
        permanents(creature()),
        Quality::Power,
        Prompt::new(Purpose::Choose),
    ),
    modify(
        those(),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::SigardasVanguard
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&DOUBLE_STRIKE_FOR_DIFFERENT_POWERS),
        whenever_attacks(&DOUBLE_STRIKE_FOR_DIFFERENT_POWERS).in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VANGUARD: &str = Card::SigardasVanguard;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("creatures with different powers gain double strike")
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::GrizzlyBears,
                        Card::HillGiant,
                    ],
                )
                .battlefield(P1, &[Card::SavannahLions])
                .hand(P0, &[VANGUARD])
                .actions(&[
                    ME.casts(VANGUARD),
                    Resolve,
                    Resolve,
                    ME.picks_up_to(Card::GrizzlyBears),
                    ME.picks_up_to(Card::HillGiant),
                    ME.has(Zone::Battlefield, VANGUARD, 1),
                ]),
        ];
}
