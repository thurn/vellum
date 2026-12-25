// Generated from the card store by `just card header`: notes go below the end marker.
//! Markov Enforcer {4}{R}{R}
//! Creature — Vampire Soldier, 6/6
//!
//! Whenever this creature or another Vampire you control enters, this creature fights up to one
//! target creature an opponent controls.
//! Whenever a creature dealt damage by this creature this turn dies, create a Blood token. (It's an
//! artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 06c52c0a0fc1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::MarkovEnforcer
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&fight(this(), target())),
        Ability::triggered(&TRIGGER_1).effect(&create_tokens(you(), &BLOOD, 1)),
    ])
    .card()
    .creating(&[&BLOOD]);
