// Generated from the card store by `just card header`: notes go below the end marker.
//! Pummeler for Hire {4}{G}
//! Creature — Giant Mercenary, 4/4
//!
//! Reach, vigilance
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When this creature enters, you gain X life, where X is the greatest power among Giants you
//! control.
// End of the generated card header.
// Provisional (unread adb09daaf99c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PummelerForHire
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Giant),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            }),
    ])
    .card();
