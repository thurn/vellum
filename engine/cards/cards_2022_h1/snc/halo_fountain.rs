// Generated from the card store by `just card header`: notes go below the end marker.
//! Halo Fountain {2}{W}
//! Artifact
//!
//! {W}, {T}, Untap a tapped creature you control: Create a 1/1 green and white Citizen creature
//! token.
//! {W}{W}, {T}, Untap two tapped creatures you control: Draw a card.
//! {W}{W}{W}{W}{W}, {T}, Untap fifteen tapped creatures you control: You win the game.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::HaloFountain
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{W}"),
            &[CostPart::TAP, CostPart::untap_n(creature(), 1)],
        ))
        .effect(&create_tokens(you(), &CITIZEN, 1)),
        Ability::activated(Cost::of(
            mana("{W}{W}"),
            &[CostPart::TAP, CostPart::untap_n(creature(), 2)],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(
            mana("{W}{W}{W}{W}{W}"),
            &[CostPart::TAP, CostPart::untap_n(creature(), 15)],
        ))
        .effect(&Effect::Turn(TurnEffect::WinGame(Players::You))),
    ])
    .card()
    .creating(&[&CITIZEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
