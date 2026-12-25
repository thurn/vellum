// Generated from the card store by `just card header`: notes go below the end marker.
//! Insolence {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature becomes tapped, this Aura deals 2 damage to that creature's
//! controller.
// End of the generated card header.
// Provisional (unread 98609f1b82c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Insolence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&deal_damage_to(controller_of(that_card()), 2)),
    ])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();
