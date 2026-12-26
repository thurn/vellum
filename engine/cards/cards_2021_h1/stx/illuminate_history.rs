// Generated from the card store by `just card header`: notes go below the end marker.
//! Illuminate History {2}{R}{R}
//! Sorcery — Lesson
//!
//! Discard any number of cards, then draw that many cards. Then if there are seven or more cards in
//! your graveyard, create a 3/2 red and white Spirit creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Illuminate History
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::IlluminateHistory
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_up_to(you(), 255),
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
        if_then(
            Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &create_tokens(you(), &SPIRIT, 1),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::StopThen])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
