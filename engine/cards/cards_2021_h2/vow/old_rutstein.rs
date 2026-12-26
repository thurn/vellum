// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Rutstein {1}{B}{G}
//! Legendary Creature — Human Peasant, 1/4
//!
//! When Old Rutstein enters and at the beginning of your upkeep, mill a card. If a land card is
//! milled this way, create a Treasure token. If a creature card is milled this way, create a 1/1
//! green Insect creature token. If a noncreature, nonland card is milled this way, create a Blood
//! token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Old Rutstein
use crate::tokens::{BLOOD, TREASURE};
static INSECT: CardDef = Token::InsectTokenG11.card();
static MILLED_LAND: Objects = Objects::Matching(&Objects::Milled, Filter::Types(Types::LAND));
static MILLED_CREATURE: Objects =
    Objects::Matching(&Objects::Milled, Filter::Types(Types::CREATURE));
static MILLED_NEITHER: Objects = Objects::Matching(
    &Objects::Milled,
    Filter::All(&[
        Filter::Not(&Filter::Types(Types::CREATURE)),
        Filter::Not(&Filter::Types(Types::LAND)),
    ]),
);
/// `Objects::Milled` still names the milled card after a token is made, so that a land creature
/// card makes both a Treasure and an Insect.
static MILL_AND_REWARD: Effect = sequence(&[
    mill(you(), 1),
    if_then(exists(&MILLED_LAND), &create_tokens(you(), &TREASURE, 1)),
    if_then(exists(&MILLED_CREATURE), &create_tokens(you(), &INSECT, 1)),
    if_then(exists(&MILLED_NEITHER), &create_tokens(you(), &BLOOD, 1)),
]);

pub static CARD: CardDef = Printed::OldRutstein
    .abilities(&[
        when_enters(&MILL_AND_REWARD),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&MILL_AND_REWARD)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&TREASURE, &INSECT, &BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
