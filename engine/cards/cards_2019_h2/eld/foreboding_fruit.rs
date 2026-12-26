// Generated from the card store by `just card header`: notes go below the end marker.
//! Foreboding Fruit {2}{B}
//! Sorcery
//!
//! Target player draws two cards and loses 2 life.
//! Adamant — If at least three black mana was spent to cast this spell, create a Food token. (It's
//! an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ForebodingFruit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 2),
            lose_life(target_player(), 2),
            if_then(
                Condition::SpentMana(mana("{B}{B}{B}")),
                &create_tokens(you(), &FOOD, 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
