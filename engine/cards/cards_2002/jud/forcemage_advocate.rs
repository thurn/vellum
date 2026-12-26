// Generated from the card store by `just card header`: notes go below the end marker.
//! Forcemage Advocate {1}{G}
//! Creature — Centaur Shaman, 2/1
//!
//! {T}: Return target card from an opponent's graveyard to their hand. Put a +1/+1 counter on
//! target creature.
// End of the generated card header.
// Provisional (unread 1bc335b76f59, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcemageAdvocate
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .card();
