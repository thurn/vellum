// Generated from the card store by `just card header`: notes go below the end marker.
//! Jedit Ojanen of Efrava {3}{G}{G}{G}
//! Legendary Creature — Cat Warrior, 5/5
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior creature token with
//! forestwalk.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jedit Ojanen of Efrava
static CAT_WARRIOR: CardDef = Token::CatWarriorToken.keywords(Keywords::FORESTWALK).card();
static PAIRED_EFFECT_1: Effect = create_tokens(you(), &CAT_WARRIOR, 1);

pub static CARD: CardDef = Printed::JeditOjanenOfEfrava
    .keywords(Keywords::FORESTWALK)
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_1),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_1)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&CAT_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
