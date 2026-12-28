// Generated from the card store by `just card header`: notes go below the end marker.
//! Price of Glory {2}{R}
//! Enchantment
//!
//! Whenever a player taps a land for mana, if it's not that player's turn, destroy that land.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriceOfGlory
    .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
        vellum_card::Subject::A(Filter::Types(Types::LAND)),
        Players::EachPlayer,
    ))
    .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
    .effect(&destroy(that_card()))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Land)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
