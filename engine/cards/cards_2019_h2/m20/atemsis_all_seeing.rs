// Generated from the card store by `just card header`: notes go below the end marker.
//! Atemsis, All-Seeing {3}{U}{U}{U}
//! Legendary Creature — Sphinx, 4/5
//!
//! Flying
//! {2}{U}, {T}: Draw two cards, then discard a card.
//! Whenever Atemsis deals damage to an opponent, you may reveal your hand. If cards with at least
//! six different mana values are revealed this way, that player loses the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtemsisAllSeeing
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&may(
            you(),
            &sequence(&[
                Effect::Reveal(hand_of(&you())),
                if_then(
                    Condition::Compare(
                        Amount::Distinct(Quality::ManaValue, &Objects::Those),
                        Comparison::AtLeast,
                        Amount::Fixed(6),
                    ),
                    &lose_game(that_player()),
                ),
            ]),
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
