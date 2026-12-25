// Generated from the card store by `just card header`: notes go below the end marker.
//! Leafdrake Roost {3}{G}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{G}{U}, {T}: Create a 2/2 green and blue Drake creature token with flying."
// End of the generated card header.
// Provisional (unread 211e660967cc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Leafdrake Roost
static DRAKE: CardDef = Token::DrakeToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LeafdrakeRoost
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{G}{U}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &DRAKE,
            1,
        )),
    ])
    .card()
    .creating(&[&DRAKE]);
