// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight-Breath Catoblepas {4}{B}{B}
//! Creature — Beast, 3/2
//!
//! When this creature enters, target creature an opponent controls gets -X/-X until end of turn,
//! where X is your devotion to black. (Each {B} in the mana costs of permanents you control counts
//! toward your devotion to black.)
// End of the generated card header.
// Provisional (unread 56b1c9d45fba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightBreathCatoblepas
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
            &[Modification::minus_pt_by(
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLACK,
                },
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLACK,
                },
            )],
            Duration::EndOfTurn,
        ))])
    .card();
