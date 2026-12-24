// Generated from the card store by `just card header`: notes go below the end marker.
//! Security Blockade {2}{W}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, create a 2/2 white Knight creature token with vigilance.
//! Enchanted land has "{T}: Prevent the next 1 damage that would be dealt to you this turn."
// End of the generated card header.
// Provisional (unread b8fe1432e177, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Security Blockade
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::SecurityBlockade
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&create_tokens(you(), &KNIGHT, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::TAP).effect(&prevent_next_damage(Recipients::Players(you()), 1))
    ])
    .card()
    .creating(&[&KNIGHT]);
