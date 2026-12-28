// Generated from the card store by `just card header`: notes go below the end marker.
//! Synthetic Destiny {4}{U}{U}
//! Instant
//!
//! Exile all creatures you control. At the beginning of the next end step, reveal cards from the
//! top of your library until you reveal that many creature cards, put all creature cards revealed
//! this way onto the battlefield, then shuffle the rest of the revealed cards into your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyntheticDestiny
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(permanents(creature_you_control())),
            delay_carrying(1, Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &Effect::RevealUntilCounted {
                player: you(),
                filter: creature(),
                count: Amount::Carried,
                then: &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
            },
        ),
    ])
    .card();
