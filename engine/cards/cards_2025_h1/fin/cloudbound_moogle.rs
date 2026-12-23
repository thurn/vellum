// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudbound Moogle {3}{W}{W}
//! Creature — Moogle, 2/3
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on target creature.
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudboundMoogle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card();
