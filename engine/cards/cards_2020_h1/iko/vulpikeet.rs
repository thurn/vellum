// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulpikeet {3}{W}
//! Creature — Fox Bird, 2/3
//!
//! Mutate {2}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Flying
//! Whenever this creature mutates, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 2270687e92de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vulpikeet
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::mutate(mana("{2}{W}"), 1)])
    .card();
