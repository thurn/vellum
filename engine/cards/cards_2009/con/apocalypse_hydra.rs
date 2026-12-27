// Generated from the card store by `just card header`: notes go below the end marker.
//! Apocalypse Hydra {X}{R}{G}
//! Creature — Hydra, 0/0
//!
//! This creature enters with X +1/+1 counters on it. If X is 5 or more, it enters with an
//! additional X +1/+1 counters on it.
//! {1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If X is 5 or more".
static FIVE_OR_MORE: Condition =
    Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5));
static X_COUNTERS: Replacement =
    Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::X);

pub static CARD: CardDef = Printed::ApocalypseHydra
    .abilities(&[
        Ability::replacing(&X_COUNTERS),
        Ability::replacing(&X_COUNTERS)
            .only_if(&FIVE_OR_MORE)
            .in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
