// Generated from the card store by `just card header`: notes go below the end marker.
//! Asmira, Holy Avenger {2}{G}{W}
//! Legendary Creature — Human Cleric, 2/3
//!
//! Flying
//! At the beginning of each end step, put a +1/+1 counter on Asmira for each creature put into your
//! graveyard from the battlefield this turn.
// End of the generated card header.
// Provisional (unread 2508e8ce68d2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AsmiraHolyAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                        &Filter::Types(Types::CREATURE),
                        Some(Zone::Battlefield),
                    )),
                    Span::ThisTurn,
                ),
            },
        ),
    ])
    .card();
