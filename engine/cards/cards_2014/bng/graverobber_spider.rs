// Generated from the card store by `just card header`: notes go below the end marker.
//! Graverobber Spider {3}{G}
//! Creature — Spider, 2/4
//!
//! Reach
//! {3}{B}: This creature gets +X/+X until end of turn, where X is the number of creature cards in
//! your graveyard. Activate only once each turn.
// End of the generated card header.
// Phase draft 95fe941eb21d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraverobberSpider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{B}")))
        .once_each_turn()
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
