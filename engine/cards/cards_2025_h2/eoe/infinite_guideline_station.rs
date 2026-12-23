// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinite Guideline Station {W}{U}{B}{R}{G}
//! Legendary Artifact — Spacecraft, 7/15
//!
//! When Infinite Guideline Station enters, create a tapped 2/2 colorless Robot artifact creature
//! token for each multicolored permanent you control.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 12+.)
//! 12+ | Flying
//! Whenever Infinite Guideline Station attacks, draw a card for each multicolored permanent you
//! control.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Infinite Guideline Station
static ROBOT: CardDef = Token::RobotTokenC22.card();

/// "Multicolored permanent you control".
const MULTICOLORED: Objects = permanents(Filter::All(&[Filter::Multicolored, yours()]));

pub static CARD: CardDef = Printed::InfiniteGuidelineStation
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &ROBOT,
            Amount::Count(&MULTICOLORED),
            Arrival::TAPPED,
        )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(15)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[whenever_attacks(&Effect::Draw {
        player: you(),
        count: Amount::Count(&MULTICOLORED),
    })])
    .card()
    .creating(&[&ROBOT]);
