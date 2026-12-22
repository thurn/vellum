// Generated from the card store by `just card header`: notes go below the end marker.
//! Splash Lasher {3}{U}
//! Creature — Frog Wizard, 3/3
//!
//! Offspring {1}{U} (You may pay an additional {1}{U} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! When this creature enters, tap up to one target creature and put a stun counter on it. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplashLasher
    .abilities(&[
        Ability::offspring(),
        when_enters(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ]))
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature())),
    ])
    .casting(&[CastingOption::Offspring(mana("{1}{U}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
