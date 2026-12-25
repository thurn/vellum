// Generated from the card store by `just card header`: notes go below the end marker.
//! Find the Path {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, venture into the dungeon. (Enter the first room or advance to the next
//! room.)
//! Enchanted land has "{T}: Add {G}{G}."
// End of the generated card header.
// Provisional (unread 782408e3fcf8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FindThePath
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&venture(you())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
