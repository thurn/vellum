// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Venom {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land becomes tapped, this Aura deals 2 damage to that land's controller.
// End of the generated card header.
// Provisional (unread 8df17b5c81f5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicVenom
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&deal_damage_to(controller_of(that_card()), 2)),
    ])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Land))])])
    .card();
