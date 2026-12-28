// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulkling, Burgeoning Bruiser {2}{G}
//! Legendary Creature — Kree Skrull Hero, 2/3
//!
//! Vigilance
//! Whenever another creature you control enters, if it has greater power or toughness than
//! Hulkling, put a +1/+1 counter on Hulkling.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Another creature you control enters".
const ANOTHER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

/// "It has greater power or toughness than Hulkling."
const GREATER: Condition = Condition::Any(&[
    Condition::Compare(
        Amount::Power(Objects::TriggeredOn),
        Comparison::MoreThan,
        Amount::Power(Objects::This),
    ),
    Condition::Compare(
        Amount::Toughness(Objects::TriggeredOn),
        Comparison::MoreThan,
        Amount::Toughness(Objects::This),
    ),
]);

pub static CARD: CardDef = Printed::HulklingBurgeoningBruiser
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&ANOTHER_ENTERS)
        .only_if(&GREATER)
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
