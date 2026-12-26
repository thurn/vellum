// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenging Ghoul {3}{B}
//! Creature — Zombie, 2/2
//!
//! At the beginning of each end step, put a corpse counter on this creature for each creature that
//! died this turn.
//! Remove a corpse counter from this creature: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 0707968f2e5a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengingGhoul
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Corpse,
                count: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            },
        ),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Corpse)]))
            .effect(&regenerate(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
