// Generated from the card store by `just card header`: notes go below the end marker.
//! Ms. Bumbleflower {1}{G}{W}{U}
//! Legendary Creature — Rabbit Citizen, 1/5
//!
//! Vigilance
//! Whenever you cast a spell, target opponent draws a card. Put a +1/+1 counter on target creature.
//! It gains flying until end of turn. If this is the second time this ability has resolved this
//! turn, you draw two cards.
// End of the generated card header.
// Provisional (unread c7312b4841a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MsBumbleflower
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .targeting(&[TargetSpec::opponent(), TargetSpec::creature()])
            .effect(&sequence(&[
                draw(target_player(), 1),
                add_counters(nth_target(1), CounterKind::PlusOne, 1),
                modify(
                    nth_target(1),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Compare(
                        Amount::TimesResolvedThisTurn,
                        Comparison::Equal,
                        Amount::Fixed(2),
                    ),
                    &draw(you(), 2),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[3])
        .joined(&[Join::Stop, Join::Stop, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
