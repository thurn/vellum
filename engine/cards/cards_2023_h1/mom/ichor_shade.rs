// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichor Shade {2}{B}
//! Creature — Phyrexian Shade, 2/3
//!
//! At the beginning of your end step, if an artifact or creature was put into a graveyard from the
//! battlefield this turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorShade
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::EachPlayer,
                    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                        &Filter::AnyOf(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Types(Types::CREATURE),
                        ]),
                        Some(Zone::Battlefield),
                    )),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
