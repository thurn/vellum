// Generated from the card store by `just card header`: notes go below the end marker.
//! Majestic Auricorn {4}{W}
//! Creature — Unicorn, 4/4
//!
//! Mutate {3}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Vigilance
//! Whenever this creature mutates, you gain 4 life.
// End of the generated card header.
// Provisional (unread dd1047799227, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MajesticAuricorn
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&gain_life(you(), 4)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{W}"), 1)])
    .card();
