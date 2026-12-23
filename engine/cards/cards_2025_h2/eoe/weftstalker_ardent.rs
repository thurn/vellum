// Generated from the card store by `just card header`: notes go below the end marker.
//! Weftstalker Ardent {2}{R}
//! Creature — Drix Artificer, 2/3
//!
//! Whenever another creature or artifact you control enters, this creature deals 1 damage to each
//! opponent.
//! Warp {R} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeftstalkerArdent
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::Another(Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::ARTIFACT)),
            yours(),
        ])),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(1),
    })])
    .casting(&[CastingOption::Warp(mana("{R}"))])
    .card();
