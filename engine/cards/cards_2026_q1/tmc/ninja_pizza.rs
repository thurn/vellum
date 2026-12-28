// Generated from the card store by `just card header`: notes go below the end marker.
//! Ninja Pizza {2}{G}
//! Enchantment
//!
//! Foods you control have "{T}, Sacrifice this artifact: Add one mana of any color."
//! At the beginning of your second main phase, create a Food token. (It's an artifact with "{2},
//! {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::NinjaPizza
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Food),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&const { Trigger::first_step(TurnStep::PostcombatMain, Players::You) })
            .effect(&create_tokens(you(), &FOOD, 1)),
    ])
    .grants(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1))])
    .card()
    .creating(&[&FOOD]);
