// Generated from the card store by `just card header`: notes go below the end marker.
//! Riku of Two Reflections {2}{G}{U}{R}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Whenever you cast an instant or sorcery spell, you may pay {U}{R}. If you do, copy that spell.
//! You may choose new targets for the copy.
//! Whenever another nontoken creature you control enters, you may pay {G}{U}. If you do, create a
//! token that's a copy of that creature.
// End of the generated card header.
// Provisional (unread 97f41b50fad9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RikuOfTwoReflections
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                may_pay(you(), mana("{U}{R}")),
                if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
            ],
        )),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{G}{U}")),
            if_then(if_you_do(), &create_copy(you(), that_card())),
        ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Stop, Join::Stop])
            .refers(&[(0, Reference::That(ReferenceNoun::Spell))]),
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
    ])
    .card();
