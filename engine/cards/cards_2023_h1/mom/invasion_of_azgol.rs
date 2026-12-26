// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Azgol {B}{R}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, target player sacrifices a creature or planeswalker of their choice and
//! loses 1 life.
//!
//! Ashen Reaper
//! Creature — Zombie Elemental, 2/1
//!
//! Menace
//! At the beginning of your end step, put a +1/+1 counter on this creature if a permanent was put
//! into a graveyard from the battlefield this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfAzgol,
    PrintedShape::InvasionOfAzgol,
    &[
        Printed::InvasionOfAzgol
            .abilities(&[
                Ability::siege(),
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::player())
                    .effect(&sequence(&[
                        sacrifice_chosen(
                            target_player(),
                            Filter::AnyOf(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Types(Types::PLANESWALKER),
                            ]),
                            1,
                        ),
                        lose_life(target_player(), 1),
                    ])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::And])]),
        Printed::AshenReaper
            .keywords(Keywords::MENACE)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_then(
                    Condition::Compare(
                        Amount::Tally(
                            Players::EachPlayer,
                            Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                                &Filter::Any,
                                Some(Zone::Battlefield),
                            )),
                            Span::ThisTurn,
                        ),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &add_counters(this(), CounterKind::PlusOne, 1),
                )),
            ]),
    ],
);
