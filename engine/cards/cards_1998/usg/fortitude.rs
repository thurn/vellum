// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortitude {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Sacrifice a Forest: Regenerate enchanted creature.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 30f46f1bb35d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fortitude
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Forest,
        ))]))
        .effect(&regenerate(Objects::AttachedTo)),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .card();
