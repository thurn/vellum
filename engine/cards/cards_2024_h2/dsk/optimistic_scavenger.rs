// Generated from the card store by `just card header`: notes go below the end marker.
//! Optimistic Scavenger {W}
//! Creature — Human Scout, 1/1
//!
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, put a
//! +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::OptimisticScavenger
    .abilities(&[Ability::triggered(&EERIE)
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))
        .target(&TargetSpec::creature())])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();
