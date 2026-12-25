// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Slumlord {3}{B}{B}
//! Creature — Ogre Rogue, 3/3
//!
//! Whenever another nontoken creature dies, you may create a 1/1 black Rat creature token.
//! Rats you control have deathtouch.
// End of the generated card header.
// Provisional (unread e2c9bd347659, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ogre Slumlord
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::OgreSlumlord
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &create_tokens(you(), &RAT, 1))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Rat),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card()
    .creating(&[&RAT]);
