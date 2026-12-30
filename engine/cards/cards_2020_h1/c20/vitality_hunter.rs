// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitality Hunter {3}{W}
//! Creature — Nightmare, 3/4
//!
//! Lifelink
//! {X}{W}{W}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it
//! becomes monstrous.)
//! When this creature becomes monstrous, put a lifelink counter on each of up to X target
//! creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VitalityHunter
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{W}{W}"))).effect(&Effect::Monstrosity(Amount::X)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()))
            .effect(&add_counters(target(), CounterKind::Lifelink, 1)),
    ])
    .card();
