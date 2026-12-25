// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrgan Hellkite {3}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Flying
//! {3}{R}: This creature deals 2 damage divided as you choose among one or two targets. Activate
//! only if this creature has a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 9bb8f976e782, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkarrganHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::riot(),
        Ability::activated(Cost::mana(mana("{3}{R}")))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::any_target().range(1, 2))
            .effect(&deal_divided(2)),
    ])
    .card();
