// Generated from the card store by `just card header`: notes go below the end marker.
//! Epochrasite {2}
//! Artifact Creature — Construct, 1/1
//!
//! This creature enters with three +1/+1 counters on it if you didn't cast it from your hand.
//! When this creature dies, exile it with three time counters on it and it gains suspend. (At the
//! beginning of its owner's upkeep, they remove a time counter. When the last is removed, they may
//! cast this card without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you didn't cast it from your hand": read of the spell as the permanent would enter.
const NOT_FROM_HAND: Condition = Condition::Not(&Condition::CastFrom(Objects::This, Zone::Hand));

/// The card it was, now in the graveyard it died into.
const DIED: Objects = Objects::TriggeredOnIn(Zone::Graveyard);

pub static CARD: CardDef = Printed::Epochrasite
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        ))
        .only_if(&NOT_FROM_HAND),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            exile(DIED),
            add_counters(those(), CounterKind::Time, 3),
            Effect::Keyword(&KeywordEffect::GainSuspend(those())),
        ])),
    ])
    .card();
