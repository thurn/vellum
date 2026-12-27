// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovescape {3}{W/U}{W/U}{W/U}
//! Enchantment
//!
//! ({W/U} can be paid with either {W} or {U}.)
//! Whenever a player casts a noncreature spell, counter that spell. That player creates X 1/1 white
//! and blue Bird creature tokens with flying, where X is the spell's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Dovescape
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Dovescape
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachPlayer,
        Filter::Not(&Filter::Types(Types::CREATURE)),
    ))
    .effect(&sequence(&[
        counter(that_card()),
        create_tokens_arriving(
            that_player(),
            &BIRD,
            Amount::ManaValue(that_card()),
            Arrival::NONE,
        ),
    ]))])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
