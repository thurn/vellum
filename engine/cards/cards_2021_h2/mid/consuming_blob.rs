// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Blob {3}{G}{G}
//! Creature — Ooze, */*+1
//!
//! Consuming Blob's power is equal to the number of card types among cards in your graveyard and
//! its toughness is equal to that number plus 1.
//! At the beginning of your end step, create a green Ooze creature token with "This token's power
//! is equal to the number of card types among cards in your graveyard and its toughness is equal to
//! that number plus 1."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TYPES: Amount = Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You));
static OOZE: CardDef = Token::OozeToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&TYPES, &Amount::Plus(1, &TYPES))],
    })])
    .card();
pub static CARD: CardDef = Printed::ConsumingBlob
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&TYPES, &Amount::Plus(1, &TYPES))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            you(),
            &OOZE,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&OOZE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
