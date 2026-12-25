// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Mastery {3}{B}{B}
//! Enchantment
//!
//! Zombies you control get +1/+1.
//! When this enchantment enters, create two 2/2 black Zombie creature tokens.
// End of the generated card header.
// Provisional (unread 4593cc186887, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Liliana's Mastery
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::LilianasMastery
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        when_enters(&create_tokens(you(), &ZOMBIE, 2)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
