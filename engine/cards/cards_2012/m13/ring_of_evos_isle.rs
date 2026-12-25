// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of Evos Isle {2}
//! Artifact — Equipment
//!
//! {2}: Equipped creature gains hexproof until end of turn. (It can't be the target of spells or
//! abilities your opponents control.)
//! At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's blue.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 1b197c6e0689, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfEvosIsle
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_then(
            Condition::Is(Objects::AttachedTo, Filter::Colors(Colors::BLUE)),
            &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
        )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
