// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Torchmaster {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! At the beginning of combat on your turn, you may blight 1. When you do, target creature gains
//! haste until end of turn. (To blight 1, put a -1/-1 counter on a creature you control.)
// End of the generated card header.
// Provisional (unread 642dc4c35e1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarrenTorchmaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(
                    you(),
                    &Effect::Keyword(&KeywordEffect::Blight {
                        player: Players::You,
                        count: Amount::Fixed(1),
                    }),
                ),
                reflexive(Condition::Did, 1),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
