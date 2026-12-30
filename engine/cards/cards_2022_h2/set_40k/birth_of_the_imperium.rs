// Generated from the card store by `just card header`: notes go below the end marker.
//! Birth of the Imperium {2}{W}{U}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 2/2 white Astartes Warrior creature token with vigilance for each opponent you
//! have.
//! II — Each opponent sacrifices a creature of their choice.
//! III — Draw two cards for each opponent who controls fewer creatures than you.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ASTARTES_WARRIOR: CardDef = unprinted_token(
    "Astartes Warrior Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Astartes, Subtype::Warrior]),
    Colors::WHITE,
    Some((2, 2)),
)
.keywords(Keywords::VIGILANCE)
.card();

static OPPONENTS: Amount = Amount::PlayerCount(Players::EachOpponent);
static CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));
/// The opponents who control as many creatures as you or more.
static AT_LEAST_AS_MANY: Amount =
    Amount::PlayersWithAtLeastMore(Players::EachOpponent, 0, &CREATURES);
static FEWER: Amount = Amount::Difference(&OPPONENTS, &AT_LEAST_AS_MANY);

pub static CARD: CardDef = Printed::BirthOfTheImperium
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens_arriving(
            you(),
            &ASTARTES_WARRIOR,
            OPPONENTS,
            Arrival::NONE,
        )),
        Ability::chapter(2).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::chapter(3).effect(&Effect::Draw {
            player: you(),
            count: Amount::Times(2, &FEWER),
        }),
    ])
    .card()
    .creating(&[&ASTARTES_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
