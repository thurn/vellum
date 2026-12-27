// Generated from the card store by `just card header`: notes go below the end marker.
//! Immortal Coil {2}{B}{B}
//! Artifact
//!
//! {T}, Exile two cards from your graveyard: Draw a card.
//! If damage would be dealt to you, prevent that damage. Exile a card from your graveyard for each
//! 1 damage prevented this way.
//! When there are no cards in your graveyard, you lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmortalCoil
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::exile(2, Zone::Graveyard, Filter::Any),
        ]))
        .effect(&draw(you(), 1)),
        Ability::replacing(&Replacement::prevents_damage_and_exiles_from_graveyard(
            &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Players(Players::You)),
                combat: None,
            },
        )),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&lose_game(you())),
    ])
    .wordings(&[Wording::of(2).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
