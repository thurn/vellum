// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Eternal Oketra {3}{W}{W}
//! Legendary Creature — Zombie God, 3/6
//!
//! Double strike
//! Whenever you cast a creature spell, create a 4/4 black Zombie Warrior creature token with
//! vigilance.
//! When God-Eternal Oketra dies or is put into exile from the battlefield, you may put it into its
//! owner's library third from the top.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: God-Eternal Oketra
static ZOMBIE_WARRIOR: CardDef = Token::ZombieWarriorToken
    .keywords(Keywords::VIGILANCE)
    .card();

pub static CARD: CardDef = Printed::GodEternalOketra
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&create_tokens(you(), &ZOMBIE_WARRIOR, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::DiesOrExiled,
            vellum_card::Subject::This,
        ))
        .effect(&may(
            you(),
            &put_into_library(that_card_where_it_went(), LibraryPosition::FromTop(3)),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&ZOMBIE_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
