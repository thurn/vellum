// Generated from the card store by `just card header`: notes go below the end marker.
//! Avabruck Caretaker {4}{G}{G}
//! Creature — Human Werewolf, 4/4
//!
//! Hexproof
//! At the beginning of combat on your turn, put two +1/+1 counters on another target creature you
//! control.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Hollowhenge Huntmaster
//! Creature — Werewolf, 6/6
//!
//! Hexproof
//! Other permanents you control have hexproof.
//! At the beginning of combat on your turn, put two +1/+1 counters on each creature you control.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 6053dd9c037d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AvabruckCaretaker,
    PrintedShape::AvabruckCaretaker,
    &[
        Printed::AvabruckCaretaker
            .keywords(Keywords::HEXPROOF)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                    .target(
                        &TargetSpec::one(
                            TargetKind::Permanent,
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]),
                        )
                        .other(),
                    )
                    .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
                Ability::daybound(),
            ]),
        Printed::HollowhengeHuntmaster
            .keywords(Keywords::HEXPROOF)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::Other(&permanents(Filter::Whose(&Players::You))),
                    condition: None,
                    modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
                }),
                Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                    .effect(&add_counters(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        CounterKind::PlusOne,
                        2,
                    )),
                Ability::nightbound(),
            ]),
    ],
);
