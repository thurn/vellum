// Generated from the card store by `just card header`: notes go below the end marker.
//! Archipelagore {5}{U}{U}
//! Creature — Leviathan, 7/7
//!
//! Mutate {5}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Whenever this creature mutates, tap up to X target creatures, where X is the number of times
//! this creature has mutated. Those creatures don't untap during their controller's next untap
//! step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of targets is settled as the ability goes on the stack (CR 603.3d, CR 601.2c), so it
/// is the number the trigger carries. A creature that is tapped already may be one of them, and
/// stays tapped through its controller's next untap step (the card's ruling).
pub static CARD: CardDef = Printed::Archipelagore
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                creature(),
            ))
            .where_x()
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{5}{U}"), 1)])
    .card();
