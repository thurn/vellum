// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Investigator {3}{U}
//! Creature — Spirit, 2/3
//!
//! Flying
//! When this creature enters, investigate X times, where X is the number of opponents you have. (To
//! investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
//! Whenever you draw your second card each turn, create a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ethereal Investigator
use crate::tokens::investigate;
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef =
    Printed::EtherealInvestigator
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .where_x()
                .effect(&do_times(
                    &Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
                    &investigate(),
                )),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &SPIRIT, 1)),
        ])
        .card()
        .creating(&[&crate::tokens::CLUE, &SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
