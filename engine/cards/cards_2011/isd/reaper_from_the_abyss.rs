// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper from the Abyss {3}{B}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! Morbid — At the beginning of each end step, if a creature died this turn, destroy target
//! non-Demon creature.
// End of the generated card header.
// Provisional (unread 28ef0a7de861, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReaperFromTheAbyss
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Demon)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
