// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Xathrid {2}
//! Artifact — Equipment
//!
//! {2}: Regenerate equipped creature. (The next time that creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
//! At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's black.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread ea0d563ce428, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfXathrid
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(Objects::AttachedTo)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::BLACK)),
            &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
        )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
