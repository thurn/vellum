// Generated from the card store by `just card header`: notes go below the end marker.
//! Grazilaxx, Illithid Scholar {1}{U}{U}
//! Legendary Creature — Horror, 3/2
//!
//! Whenever a creature you control becomes blocked, you may return it to its owner's hand.
//! Whenever one or more creatures you control deal combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 593b1a2df5ca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::GrazilaxxIllithidScholar
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &return_to_hand(that_card()))),
        Ability::triggered(&TRIGGER_1).effect(&draw(you(), 1)),
    ])
    .card();
