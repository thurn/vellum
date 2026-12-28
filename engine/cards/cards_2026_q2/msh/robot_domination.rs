// Generated from the card store by `just card header`: notes go below the end marker.
//! Robot Domination {3}{B}
//! Enchantment — Plan
//!
//! Whenever one or more creature cards are put into your graveyard from anywhere, you draw a card,
//! lose 1 life, and put a plan counter on this enchantment.
//! When the third plan counter is put on this enchantment, sacrifice it and create three 2/2
//! colorless Robot Villain artifact creature tokens.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Robot Domination
static ROBOT_VILLAIN: CardDef = Token::RobotVillainToken.card();

pub static CARD: CardDef = Printed::RobotDomination
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&sequence(&[
            draw(you(), 1),
            lose_life(you(), 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            3,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            create_tokens(you(), &ROBOT_VILLAIN, 3),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::And, Join::And, Join::And])])
    .card()
    .creating(&[&ROBOT_VILLAIN]);
