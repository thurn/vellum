// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Tracker {B}
//! Creature — Human Pirate, 1/1
//!
//! {1}{B}, {T}: Exile two target cards from an opponent's graveyard. This creature explores.
//! (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise,
//! put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread ef488d548993, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadeyeTracker
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly(
                2,
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&sequence(&[exile(target()), explore(this())])),
    ])
    .card();
