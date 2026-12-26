// Generated from the card store by `just card header`: notes go below the end marker.
//! Join the Maestros {4}{B}
//! Sorcery
//!
//! Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When
//! you do, copy this spell.)
//! Create a 4/3 black Ogre Warrior creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Join the Maestros
static OGRE_WARRIOR: CardDef = Token::OgreWarriorToken.card();

pub static CARD: CardDef = Printed::JoinTheMaestros
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &OGRE_WARRIOR, 1))])
    .casting(&[CastingOption::Casualty(2)])
    .card()
    .creating(&[&OGRE_WARRIOR]);
