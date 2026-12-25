// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimestopper Sprite {2}{U}
//! Creature — Faerie Detective, 2/2
//!
//! As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total
//! mana value 6 or greater from your graveyard.)
//! Flying
//! When this creature enters, tap target creature. If evidence was collected, put a stun counter on
//! it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimestopperSprite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Paid(CastingKind::Evidence),
                &add_counters(target(), CounterKind::Stun, 1),
            ),
        ]))])
    .casting(&[CastingOption::Evidence(6)])
    .card();
