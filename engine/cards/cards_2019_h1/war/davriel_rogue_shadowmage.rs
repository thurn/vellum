// Generated from the card store by `just card header`: notes go below the end marker.
//! Davriel, Rogue Shadowmage {2}{B}
//! Legendary Planeswalker — Davriel, loyalty 3
//!
//! At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand,
//! Davriel deals 2 damage to them.
//! −1: Target player discards a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DavrielRogueShadowmage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::AtMost,
                Amount::Fixed(1),
            ))
            .effect(&deal_damage_to(that_player(), 2)),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
