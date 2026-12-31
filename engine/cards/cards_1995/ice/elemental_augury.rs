// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Augury {U}{B}{R}
//! Enchantment
//!
//! {3}: Look at the top three cards of target player's library, then put them back in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElementalAugury
    .abilities(&[Ability::activated(Cost::of(mana("{3}"), &[]))
        .target(&TargetSpec::player())
        .effect(&Effect::Dig {
            player: you(),
            library: Some(&target_player()),
            look: Amount::Fixed(3),
            take: Taken::None,
            top: 0,
            top_optional: false,
            rest: LibraryRest::Top,
        })])
    .card();
