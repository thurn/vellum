// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Entity {2}{W}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! {X}: Until end of turn, creatures you control have base power and toughness X/X and gain all
//! creature types.
// End of the generated card header.
// Provisional (unread aa61324c2d68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorEntity
    .keywords(Keywords::CHANGELING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{X}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::SetBasePt(&Amount::X, &Amount::X),
                Modification::AddEveryCreatureType,
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
