// Generated from the card store by `just card header`: notes go below the end marker.
//! Viral Spawning {2}{G}
//! Sorcery
//!
//! Create a 3/3 green Phyrexian Beast creature token with toxic 1. (Players dealt combat damage by
//! it also get a poison counter.)
//! Corrupted — As long as an opponent has three or more poison counters and this card is in your
//! graveyard, it has flashback {2}{G}. (You may cast this card from your graveyard for its
//! flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);
// Token printings as made by: Viral Spawning
static PHYREXIAN_BEAST: CardDef = Token::PhyrexianBeastToken
    .abilities(&[Ability::toxic(1)])
    .card();

pub static CARD: CardDef = Printed::ViralSpawning
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &PHYREXIAN_BEAST, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .flashback_only_if(&CORRUPTED)
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card()
    .creating(&[&PHYREXIAN_BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
