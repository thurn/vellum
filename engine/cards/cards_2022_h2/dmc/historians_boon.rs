// Generated from the card store by `just card header`: notes go below the end marker.
//! Historian's Boon {3}{W}
//! Enchantment
//!
//! Whenever this enchantment or another nontoken enchantment you control enters, create a 1/1 white
//! Soldier creature token.
//! Whenever the final chapter ability of a Saga you control triggers, create a 4/4 white Angel
//! creature token with flying and vigilance.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SOLDIER: CardDef = Token::SoldierTokenW.card();
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::HistoriansBoon
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::triggered(&Trigger::final_saga_chapter_triggers(Players::You))
            .effect(&create_tokens(you(), &ANGEL, 1)),
    ])
    .card()
    .creating(&[&SOLDIER, &ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
