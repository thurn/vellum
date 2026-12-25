// Generated from the card store by `just card header`: notes go below the end marker.
//! Moodmark Painter {2}{B}{B}
//! Creature — Human Shaman, 2/3
//!
//! Undergrowth — When this creature enters, target creature gains menace and gets +X/+0 until end
//! of turn, where X is the number of creature cards in your graveyard. (It can't be blocked except
//! by two or more creatures.)
// End of the generated card header.
// Provisional (unread 73ec0275cfc3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoodmarkPainter
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .undergrowth()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::MENACE),
                Modification::pt_by(
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    )),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
