// Generated from the card store by `just card header`: notes go below the end marker.
//! Beifong's Bounty Hunters {2}{B}{G}
//! Creature — Human Mercenary, 4/4
//!
//! Whenever a nonland creature you control dies, earthbend X, where X is that creature's power.
//! (Target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1
//! counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeifongsBountyHunters
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::A(Filter::All(&[creature(), nonland(), yours()])),
    ))
    .target(&earthbend_target())
    .effect(&earthbend(target(), Amount::Power(that_card())))])
    .card();
