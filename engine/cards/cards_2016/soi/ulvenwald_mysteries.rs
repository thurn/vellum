// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulvenwald Mysteries {2}{G}
//! Enchantment
//!
//! Whenever a nontoken creature you control dies, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Clue, create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Provisional (unread cde1208612d6, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ulvenwald Mysteries
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::UlvenwaldMysteries
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&investigate()),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
                )
            },
        )
        .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE, &HUMAN_SOLDIER]);
