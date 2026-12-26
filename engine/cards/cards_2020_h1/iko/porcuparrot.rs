// Generated from the card store by `just card header`: notes go below the end marker.
//! Porcuparrot {3}{R}
//! Creature — Bird Beast, 3/4
//!
//! Mutate {2}{R} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! {T}: This creature deals X damage to any target, where X is the number of times this creature
//! has mutated.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

/// The number of times this creature has mutated.
const MUTATIONS: Amount = Amount::TimesMutated(Objects::This);

pub static CARD: CardDef = Printed::Porcuparrot
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: MUTATIONS,
            }),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{2}{R}"), 1)])
    .card();
