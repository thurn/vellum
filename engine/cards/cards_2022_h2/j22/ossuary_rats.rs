// Generated from the card store by `just card header`: notes go below the end marker.
//! Ossuary Rats {5}{B}
//! Creature — Rat, 3/2
//!
//! When this creature enters, it deals X damage to target creature or planeswalker an opponent
//! controls, where X is the number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread dca195ca057b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OssuaryRats
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        })])
    .card();
