// Generated from the card store by `just card header`: notes go below the end marker.
//! Haru, Hidden Talent {1}{G}
//! Legendary Creature — Human Peasant Ally, 1/1
//!
//! Whenever another Ally you control enters, earthbend 1. (Target land you control becomes a 0/0
//! creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled,
//! return it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaruHiddenTalent
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::Another(Filter::All(&[Filter::Subtype(Subtype::Ally), yours()])),
    ))
    .target(&earthbend_target())
    .effect(&earthbend(target(), Amount::Fixed(1)))])
    .card();
