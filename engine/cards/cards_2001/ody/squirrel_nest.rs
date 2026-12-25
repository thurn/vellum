// Generated from the card store by `just card header`: notes go below the end marker.
//! Squirrel Nest {1}{G}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Create a 1/1 green Squirrel creature token."
// End of the generated card header.
// Provisional (unread 88c1e2115e75, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Squirrel Nest
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::SquirrelNest
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&create_tokens(you(), &SQUIRREL, 1))])
    .card()
    .creating(&[&SQUIRREL]);
