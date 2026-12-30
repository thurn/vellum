// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Home Guard {3}{W}
//! Creature — Human Soldier, 1/6
//!
//! At end of combat, if this creature attacked or blocked this combat, put a -0/-1 counter on this
//! creature and create a 0/1 white Deserter creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DESERTER: CardDef = unprinted_token(
    "Deserter Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Deserter]),
    Colors::WHITE,
    Some((0, 1)),
)
.card();

pub static CARD: CardDef = Printed::KjeldoranHomeGuard
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer))
            .only_if(&Condition::AttackedOrBlockedThisCombat(this()))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::MinusZeroMinusOne, 1),
                create_tokens(you(), &DESERTER, 1),
            ])),
    ])
    .card()
    .creating(&[&DESERTER]);
