// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaman en-Kor {1}{W}
//! Creature — Kor Cleric Shaman, 1/2
//!
//! {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target
//! creature you control instead.
//! {1}{W}: The next time a source of your choice would deal damage to target creature this turn,
//! that damage is dealt to this creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamanEnKor
    .abilities(&[
        Ability::activated(Cost::mana(mana("{0}")))
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&redirect_next_from_this(1, target())),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::creature())
            .effect(&redirect_next_event_from_chosen_source_to_target(
                Recipients::Permanents(Objects::This),
            )),
    ])
    .card();
