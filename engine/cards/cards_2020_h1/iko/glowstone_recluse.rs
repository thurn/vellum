// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowstone Recluse {2}{G}
//! Creature — Spider, 2/3
//!
//! Mutate {3}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Reach
//! Whenever this creature mutates, put two +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread a7533d213671, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlowstoneRecluse
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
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
    .casting(&[CastingOption::mutate(mana("{3}{G}"), 1)])
    .card();
