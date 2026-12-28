// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Cowl, Master of Evil {2}{B}
//! Legendary Creature — Human Villain, 1/3
//!
//! Whenever one or more nontoken Villains you control attack a player, you create a 2/1 black
//! Villain creature token with menace. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Crimson Cowl, Master of Evil
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Not(&Filter::Token),
    ]),
    Declared::at_least(1).at_player(),
);
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::CrimsonCowlMasterOfEvil
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &VILLAIN, 1))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&VILLAIN]);
