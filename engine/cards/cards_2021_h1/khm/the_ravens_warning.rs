// Generated from the card store by `just card header`: notes go below the end marker.
//! The Raven's Warning {1}{W}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 1/1 blue Bird creature token with flying. You gain 2 life.
//! II — Whenever one or more creatures you control with flying deal combat damage to a player this
//! turn, look at that player's hand and draw a card.
//! III — You may put a card you own from outside the game on top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdTokenU.keywords(Keywords::FLYING).card();

const FLIERS_CONNECT: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        yours(),
        Filter::Keywords(Keywords::FLYING),
    ]),
    Players::EachPlayer,
)
.until(Duration::EndOfTurn);

pub static CARD: CardDef = Printed::TheRavensWarning
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            create_tokens(you(), &BIRD, 1),
            gain_life(you(), 2),
        ])),
        Ability::chapter(2).effect(&grant_trigger(3)),
        Ability::chapter(3).effect(&wish_onto_library()),
        Ability::triggered(&FLIERS_CONNECT).effect(&sequence(&[
            look_at(you(), hand_of(&that_player())),
            draw(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&BIRD]);
