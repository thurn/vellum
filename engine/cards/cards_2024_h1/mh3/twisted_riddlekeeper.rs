// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Riddlekeeper {8}
//! Creature — Eldrazi Sphinx, 5/5
//!
//! Emerge {5}{C}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, tap up to two target permanents. Put a stun counter on each of them.
//! (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistedRiddlekeeper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ]))])
    .casting(&[CastingOption::emerge(
        mana("{5}{C}{U}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
