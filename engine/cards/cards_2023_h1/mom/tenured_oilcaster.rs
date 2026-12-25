// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenured Oilcaster {3}{B}
//! Creature — Phyrexian Wizard, 2/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! This creature gets +3/+0 as long as an opponent has eight or more cards in their graveyard.
//! Whenever this creature attacks or blocks, each player mills a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = mill(each_player(), 1);

pub static CARD: CardDef = Printed::TenuredOilcaster
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&graveyard_of(&Players::You)),
                ),
                Comparison::AtLeast,
                Amount::Fixed(8),
            )),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
