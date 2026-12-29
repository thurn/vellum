// Generated from the card store by `just card header`: notes go below the end marker.
//! Abigale, Eloquent First-Year {W/B}{W/B}
//! Legendary Creature — Bird Bard, 1/1
//!
//! Flying, first strike, lifelink
//! When Abigale enters, up to one other target creature loses all abilities. Put a flying counter,
//! a first strike counter, and a lifelink counter on that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbigaleEloquentFirstYear
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::LoseAllAbilities],
                Duration::Indefinite,
            ),
            add_counters(target(), CounterKind::Flying, 1),
            add_counters(target(), CounterKind::FirstStrike, 1),
            add_counters(target(), CounterKind::Lifelink, 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
