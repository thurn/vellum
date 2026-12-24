// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man 2099, Miguel O'Hara {4}{U}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! When Spider-Man 2099 enters, return up to one target creature to its owner's hand.
//! Whenever one or more creatures you control deal combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 7b7e5f510509, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::SpiderMan2099MiguelOhara
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();
