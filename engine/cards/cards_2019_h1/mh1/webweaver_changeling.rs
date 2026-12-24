// Generated from the card store by `just card header`: notes go below the end marker.
//! Webweaver Changeling {3}{G}{G}
//! Creature — Shapeshifter, 3/5
//!
//! Changeling (This card is every creature type.)
//! Reach
//! When this creature enters, if there are three or more creature cards in your graveyard, you gain
//! 5 life.
// End of the generated card header.
// Provisional (unread 4bbb21b003a2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WebweaverChangeling
    .keywords(Keywords::CHANGELING.union(Keywords::REACH))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&gain_life(you(), 5))])
    .card();
