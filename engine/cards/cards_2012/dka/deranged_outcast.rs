// Generated from the card store by `just card header`: notes go below the end marker.
//! Deranged Outcast {1}{G}
//! Creature — Human Rogue, 2/1
//!
//! {1}{G}, Sacrifice a Human: Put two +1/+1 counters on target creature.
// End of the generated card header.
// Provisional (unread c2e734c5732d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DerangedOutcast
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Human))],
    ))
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 2))])
    .card();
