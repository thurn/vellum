// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Auramancers {2}{W}{W}
//! Creature — Human Wizard, 3/3
//!
//! Vanishing 3 (This creature enters with three time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
//! When this creature dies, if it had no time counters on it, you may search your library for an
//! enchantment card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostAuramancers
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Not(&Condition::Is(
                Objects::TriggeredOn,
                with_counter(CounterKind::Time),
            )))
            .effect(&may(
                you(),
                &search(
                    you(),
                    Filter::Types(Types::ENCHANTMENT),
                    Found::OntoBattlefield,
                ),
            )),
    ])
    .wordings(&[Wording::of(3).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();
