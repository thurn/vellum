// Generated from the card store by `just card header`: notes go below the end marker.
//! Teysa, Opulent Oligarch {1}{W}{B}
//! Legendary Creature — Human Advisor, 2/3
//!
//! Deathtouch
//! At the beginning of your end step, investigate for each opponent who lost life this turn.
//! Whenever a Clue you control is put into a graveyard from the battlefield, create a 1/1 white and
//! black Spirit creature token with flying. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate_times};

/// "Each opponent who lost life this turn".
static OPPONENTS_WHO_LOST_LIFE: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::LostLifeThisTurn(Players::You),
);

static INVESTIGATE: KeywordEffect = investigate_times(&OPPONENTS_WHO_LOST_LIFE);

const CLUE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Clue),
        Filter::Whose(&Players::You),
    ])),
);

// Token printings as made by: Teysa, Opulent Oligarch
static SPIRIT: CardDef = Token::SpiritTokenWb11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TeysaOpulentOligarch
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&Effect::Keyword(&INVESTIGATE)),
        Ability::triggered(&CLUE_DIES)
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&CLUE, &SPIRIT]);
