// Generated from the card store by `just card header`: notes go below the end marker.
//! Skanos Dragonheart {4}{G}
//! Legendary Creature — Dragon Ranger, 4/4
//!
//! Whenever Skanos Dragonheart attacks, it gets +X/+X until end of turn, where X is the greatest
//! power among other Dragons you control and Dragon cards in your graveyard.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_DRAGONS_AND_DRAGON_CARDS: Objects = Objects::And(
    &Objects::Other(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        yours(),
    ]))),
    &cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Subtype(Subtype::Dragon),
    ),
);

const X: Amount = Amount::Greatest(Stat::Power, &OTHER_DRAGONS_AND_DRAGON_CARDS);

pub static CARD: CardDef = Printed::SkanosDragonheart
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&modify(
            this(),
            &[Modification::plus_pt_by(&X, &X)],
            Duration::EndOfTurn,
        )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
