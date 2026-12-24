// Generated from the card store by `just card header`: notes go below the end marker.
//! Eshki Dragonclaw {1}{G}{U}{R}
//! Legendary Creature — Human Warrior, 4/4
//!
//! Vigilance, trample, ward {1}
//! At the beginning of combat on your turn, if you've cast both a creature spell and a noncreature
//! spell this turn, draw a card and put two +1/+1 counters on Eshki Dragonclaw.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EshkiDragonclaw
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::All(&[
                Condition::CastSpellThisTurn(Players::You, &creature()),
                Condition::CastSpellThisTurn(Players::You, &noncreature()),
            ]))
            .effect(&sequence(&[
                draw(you(), 1),
                add_counters(this(), CounterKind::PlusOne, 2),
            ])),
    ])
    .card();
