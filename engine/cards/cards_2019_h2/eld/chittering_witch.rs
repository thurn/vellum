// Generated from the card store by `just card header`: notes go below the end marker.
//! Chittering Witch {3}{B}
//! Creature — Human Warlock, 2/2
//!
//! When this creature enters, create a number of 1/1 black Rat creature tokens equal to the number
//! of opponents you have.
//! {1}{B}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chittering Witch
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::ChitteringWitch
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &RAT,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&RAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
