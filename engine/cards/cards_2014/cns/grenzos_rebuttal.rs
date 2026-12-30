// Generated from the card store by `just card header`: notes go below the end marker.
//! Grenzo's Rebuttal {4}{R}{R}
//! Sorcery
//!
//! Create a 4/4 red Ogre creature token. Starting with you, each player chooses an artifact, a
//! creature, and a land from among the permanents controlled by the player to their left. Destroy
//! each permanent chosen this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OGRE: CardDef = Token::OgreToken.card();

pub static CARD: CardDef = Printed::GrenzosRebuttal
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &OGRE, 1),
        each_chooses_by_type(
            &[Types::ARTIFACT, Types::CREATURE, Types::LAND],
            &Players::NextSeated(&Players::ThatPlayer, true),
        ),
        destroy(those()),
    ]))])
    .card()
    .creating(&[&OGRE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
