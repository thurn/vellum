// Generated from the card store by `just card header`: notes go below the end marker.
//! Xande, Dark Mage {2}{U}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Xande gets +1/+1 for each noncreature, nonland card in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[noncreature(), nonland()]),
));

pub static CARD: CardDef = Printed::XandeDarkMage
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(&CARDS, &CARDS)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
