// Generated from the card store by `just card header`: notes go below the end marker.
//! The Crystal's Chosen {5}{W}{W}
//! Sorcery
//!
//! Create four 1/1 colorless Hero creature tokens. Then put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Crystal's Chosen
static HERO: CardDef = Token::HeroToken.card();

pub static CARD: CardDef = Printed::TheCrystalsChosen
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &HERO, 4),
        add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
    ]))])
    .card()
    .creating(&[&HERO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
