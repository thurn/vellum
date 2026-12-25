// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawning Grounds {6}{G}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Create a 5/5 green Beast creature token with trample."
// End of the generated card header.
// Provisional (unread ff1eeaa3ba82, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spawning Grounds
static BEAST: CardDef = Token::BeastTokenG55.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::SpawningGrounds
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&create_tokens(you(), &BEAST, 1))])
    .card()
    .creating(&[&BEAST]);
