// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolabow, Loch Rascal {2}{U}{U}
//! Legendary Creature — Otter, 3/2
//!
//! Rulebreaker — If Tolabow, Loch Rascal is your commander, the color identity of instant and
//! sorcery cards in your deck can include one color of your choice not in your commander's color
//! identity, and your deck can have any basic land cards.
//! Whenever you cast an instant or sorcery spell, create a 1/1 blue and red Otter creature token
//! with prowess. (Whenever you cast a noncreature spell, it gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tolabow, Loch Rascal
static OTTER: CardDef = Token::OtterToken.abilities(&[Ability::prowess()]).card();

pub static CARD: CardDef = Printed::TolabowLochRascal
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(
            Rulebreaker::InstantSorceryOneExtraColorAndBasicLands,
        )),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&create_tokens(you(), &OTTER, 1)),
    ])
    .card()
    .creating(&[&OTTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
