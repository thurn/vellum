// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Unclean One {4}{B}
//! Creature — Demon, 4/5
//!
//! Reverberating Summons — At the beginning of your end step, each opponent loses 2 life. Then for
//! each opponent who has less life than you, create a 1/3 black Demon creature token named
//! Plaguebearer of Nurgle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PLAGUEBEARER: CardDef = unprinted_token(
    "Plaguebearer of Nurgle",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Demon]),
    Colors::BLACK,
    Some((1, 3)),
)
.card();

static OPPONENTS: Amount = Amount::PlayerCount(Players::EachOpponent);
static YOUR_LIFE: Amount = Amount::Life(Players::You);
/// The opponents who have as much life as you or more.
static AT_LEAST_AS_MUCH: Amount =
    Amount::PlayersWithAtLeastMore(Players::EachOpponent, 0, &YOUR_LIFE);

pub static CARD: CardDef = Printed::GreatUncleanOne
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            lose_life(each_opponent(), 2),
            create_tokens_arriving(
                you(),
                &PLAGUEBEARER,
                Amount::Difference(&OPPONENTS, &AT_LEAST_AS_MUCH),
                Arrival::NONE,
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Reverberating Summons")])
    .card()
    .creating(&[&PLAGUEBEARER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
