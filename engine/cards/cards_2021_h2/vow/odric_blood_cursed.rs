// Generated from the card store by `just card header`: notes go below the end marker.
//! Odric, Blood-Cursed {1}{R}{W}
//! Legendary Creature — Vampire Soldier, 3/3
//!
//! When Odric enters, create X Blood tokens, where X is the number of abilities from among flying,
//! first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace,
//! reach, trample, and vigilance found among creatures you control. (Count each ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

const LISTED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::OdricBloodCursed
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &BLOOD,
            Amount::AbilitiesAmong(LISTED, &permanents(creature_you_control())),
            Arrival::NONE,
        ))])
    .card()
    .creating(&[&BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::BLOOD_TOKEN;

    const ODRIC: &str = Card::OdricBloodCursed;
    // First strike and hexproof from black.
    const KNIGHT: &str = Card::KnightOfGrace;
    // Reach and hexproof from blue.
    const WEAVER: &str = Card::SporewebWeaver;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each ability counts once, and two kinds of hexproof are one ability")
                .interaction(&[KNIGHT, WEAVER])
                .hand(P0, &[ODRIC])
                .battlefield(
                    P0,
                    &[
                        KNIGHT,
                        WEAVER,
                        Prop::Flier,
                        Prop::Flier,
                        Card::Mountain,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.casts(ODRIC),
                    Resolve,
                    Resolve,
                    ME.controls(BLOOD_TOKEN, 4),
                ]),
        ];
}
