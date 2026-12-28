// Generated from the card store by `just card header`: notes go below the end marker.
//! Karona, False God {1}{W}{U}{B}{R}{G}
//! Legendary Creature — Avatar, 5/5
//!
//! Haste
//! At the beginning of each player's upkeep, that player untaps Karona and gains control of it.
//! Whenever Karona attacks, creatures of the creature type of your choice get +3/+3 until end of
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaronaFalseGod
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                Effect::Untap(this()),
                modify(
                    this(),
                    &[Modification::ControlBy(&Players::ThatPlayer)],
                    Duration::Indefinite,
                ),
            ]),
        ),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Chosen(ChosenKind::CreatureType),
                ])),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
