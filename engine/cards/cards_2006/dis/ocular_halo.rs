// Generated from the card store by `just card header`: notes go below the end marker.
//! Ocular Halo {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Draw a card."
//! {W}: Enchanted creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 57d3279e4fb9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OcularHalo
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&draw(you(), 1))])
    .card();
