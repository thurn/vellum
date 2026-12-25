// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Bridge {B}{B}{B}
//! Creature — Human Wizard, 4/4
//!
//! Whenever a nontoken creature is put into your graveyard from the battlefield, create a 2/2 black
//! Zombie creature token.
//! When a creature is put into an opponent's graveyard from the battlefield, exile this creature.
// End of the generated card header.
// Provisional (unread 79c18f9bc7fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Magus of the Bridge
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You);
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::MagusOfTheBridge
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Battlefield),
                    },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&exile(this())),
    ])
    .card()
    .creating(&[&ZOMBIE]);
