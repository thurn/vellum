// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Sky Tyrant {3}{R}
//! Enchantment
//!
//! When a source an opponent controls deals damage to you, sacrifice this enchantment. If you do,
//! create a 5/5 red Dragon creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Awaken the Sky Tyrant
use vellum_card::Subject;
static DRAGON: CardDef = Token::DragonTokenR55.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AwakenTheSkyTyrant
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::Whose(&Players::EachOpponent)),
        Players::You,
        false,
    ))
    .effect(&sequence(&[
        sacrifice(this()),
        if_then(if_you_do(), &create_tokens(you(), &DRAGON, 1)),
    ]))])
    .card()
    .creating(&[&DRAGON]);
