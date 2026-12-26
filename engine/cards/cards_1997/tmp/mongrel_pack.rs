// Generated from the card store by `just card header`: notes go below the end marker.
//! Mongrel Pack {3}{G}
//! Creature — Dog, 4/1
//!
//! When this creature dies during combat, create four 1/1 green Dog creature tokens.
// End of the generated card header.
// Provisional (unread 7fe49c601fb9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DOG: CardDef = unprinted_token(
    "Dog Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Dog]),
    Colors::GREEN,
    Some((1, 1)),
)
.card();

pub static CARD: CardDef = Printed::MongrelPack
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .triggers_while(&Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        })
        .effect(&create_tokens(you(), &DOG, 4))])
    .card()
    .creating(&[&DOG]);
