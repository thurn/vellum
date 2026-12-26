// Generated from the card store by `just card header`: notes go below the end marker.
//! Tetsuko Umezawa, Pursuer {3}{R}
//! Legendary Creature — Human Mercenary, 2/4
//!
//! Double strike
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever a creature an opponent controls with power or toughness 1 or less blocks, Tetsuko
//! Umezawa deals 1 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 36499eea2d45, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Blocks { what: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        Filter::AnyOf(&[power_at_most(1), toughness_at_most(1)]),
    ])),
);

pub static CARD: CardDef = Printed::TetsukoUmezawaPursuer
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&TRIGGER_0).effect(&deal_damage_to(
            Players::ControllerOf(Objects::TriggeredOn),
            1,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
