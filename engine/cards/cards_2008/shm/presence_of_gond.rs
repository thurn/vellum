// Generated from the card store by `just card header`: notes go below the end marker.
//! Presence of Gond {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Create a 1/1 green Elf Warrior creature token."
// End of the generated card header.
// Provisional (unread 6427fb479a47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Presence of Gond
static ELF_WARRIOR: CardDef = Token::ElfWarriorTokenG.card();

pub static CARD: CardDef = Printed::PresenceOfGond
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&create_tokens(you(), &ELF_WARRIOR, 1))])
    .card()
    .creating(&[&ELF_WARRIOR]);
