// Generated from the card store by `just card header`: notes go below the end marker.
//! Threnody Singer {1}{U}
//! Creature — Siren, 1/3
//!
//! Flash
//! Flying
//! When this creature enters, target creature an opponent controls gets -X/-0 until end of turn,
//! where X is your devotion to blue. (Each {U} in the mana costs of permanents you control counts
//! toward your devotion to blue.)
// End of the generated card header.
// Provisional (unread cbf40561c355, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrenodySinger
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::pt_by(
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLUE,
                },
                &Amount::Fixed(0),
                PtSigns::MinusPlus,
            )],
            Duration::EndOfTurn,
        ))])
    .card();
