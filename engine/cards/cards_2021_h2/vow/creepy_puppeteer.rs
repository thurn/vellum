// Generated from the card store by `just card header`: notes go below the end marker.
//! Creepy Puppeteer {3}{R}
//! Creature — Human Rogue, 4/3
//!
//! Haste
//! Whenever this creature attacks, if you attacked with exactly one other creature this combat, you
//! may have that creature's base power and toughness become 4/3 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The other creature that was declared this combat, whether or not it is still attacking.
const THE_OTHER: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    Filter::AttackedThisCombat,
])));

pub static CARD: CardDef = Printed::CreepyPuppeteer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::attacks_with(
        vellum_card::Subject::This,
        Declared::exactly(2),
        Players::You,
    ))
    .effect(&may(
        you(),
        &modify(
            THE_OTHER,
            &[Modification::SetBasePt(
                &Amount::Fixed(4),
                &Amount::Fixed(3),
            )],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
