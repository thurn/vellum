// Generated from the card store by `just card header`: notes go below the end marker.
//! L'Rell, Fierce Visionary {1}{B}{R}
//! Legendary Creature — Klingon Warrior, 1/4
//!
//! At the beginning of combat on your turn, create a 2/1 red Klingon Warrior creature token with
//! haste. Sacrifice it at the beginning of the next end step.
//! {2}, Sacrifice another creature or artifact: Surveil 1. (Look at the top card of your library.
//! You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 0b4e9fbdf205, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: L'Rell, Fierce Visionary
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::LrellFierceVisionary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens(you(), &KLINGON_WARRIOR, 1),
                delay_with(2, those()),
            ]),
        ),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]))],
        ))
        .effect(&surveil(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
