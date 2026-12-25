// Generated from the card store by `just card header`: notes go below the end marker.
//! Siani, Eye of the Storm {3}{U}
//! Legendary Creature — Djinn Monk, 3/2
//!
//! Flying
//! Whenever Siani attacks, scry X, where X is the number of attacking creatures with flying.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 0d1c06cbf479, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SianiEyeOfTheStorm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&Effect::Scry {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Keywords(Keywords::FLYING),
                ]))),
            }),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
