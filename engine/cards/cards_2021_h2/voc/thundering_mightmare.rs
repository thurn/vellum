// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Mightmare {4}{G}
//! Creature — Horse Spirit, 3/3
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as Thundering Mightmare is paired with another creature, each of those creatures has
//! "Whenever an opponent casts a spell, put a +1/+1 counter on this creature."
// End of the generated card header.
// Provisional (unread 3acb2754d9c9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingMightmare
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
