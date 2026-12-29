// Generated from the card store by `just card header`: notes go below the end marker.
//! Ian Malcolm, Chaotician {1}{U}{R}
//! Legendary Creature — Human Scientist, 2/2
//!
//! Whenever a player draws their second card each turn, that player exiles the top card of their
//! library.
//! During each player's turn, that player may cast a spell from among the cards they don't own
//! exiled with Ian Malcolm, and mana of any type can be spent to cast it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IanMalcolmChaotician
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(each_player(), 2) })
            .effect(&exile_linked(top_of_library(&that_player(), 1))),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::OneForeignCastFromLinkedExile,
            when: When::AsUsual,
        }),
    ])
    .card();
