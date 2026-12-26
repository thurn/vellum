// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere of Annihilation {X}{B}
//! Artifact
//!
//! This artifact enters with X void counters on it.
//! At the beginning of your upkeep, exile this artifact, all creatures and planeswalkers with mana
//! value less than or equal to the number of void counters on it, and all creature and planeswalker
//! cards in graveyards with mana value less than or equal to the number of void counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Mana value less than or equal to the number of void counters on it", of a creature or
/// planeswalker.
const SMALL_ENOUGH: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Void)),
    ),
]);

pub static CARD: CardDef = Printed::SphereOfAnnihilation
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Void,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&exile(
            Objects::And(
                &Objects::This,
                &Objects::And(
                    &permanents(SMALL_ENOUGH),
                    &cards_in(Zone::Graveyard, &Players::EachPlayer, SMALL_ENOUGH),
                ),
            ),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
