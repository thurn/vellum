// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Muraganda {4}{G}
//! Battle — Siege, defense 6
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, put a +1/+1 counter on target creature you control. Then that creature
//! fights up to one target creature you don't control.
//!
//! Primordial Plasm
//! Creature — Ooze, 4/4
//!
//! At the beginning of combat on your turn, another target creature gets +2/+2 and loses all
//! abilities until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfMuraganda,
    PrintedShape::InvasionOfMuraganda,
    &[
        Printed::InvasionOfMuraganda.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .targeting(&[
                    TargetSpec::permanent(creature_you_control()),
                    TargetSpec::up_to_one(
                        TargetKind::Permanent,
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&yours())]),
                    ),
                ])
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    fight(target(), nth_target(1)),
                ])),
        ]),
        Printed::PrimordialPlasm.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::You,
        ))
        .target(&TargetSpec::creature().other())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2), Modification::LoseAllAbilities],
            Duration::EndOfTurn,
        ))]),
    ],
);
