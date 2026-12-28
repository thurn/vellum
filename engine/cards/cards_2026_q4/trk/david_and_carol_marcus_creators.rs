// Generated from the card store by `just card header`: notes go below the end marker.
//! David and Carol Marcus, Creators {2}{G}
//! Legendary Creature — Human Scientist, 1/3
//!
//! When David and Carol Marcus enter, create a tapped Planet land token named New Planet with "{T}:
//! Add one mana of any color."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: David and Carol Marcus, Creators
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef = Printed::DavidAndCarolMarcusCreators
    .abilities(&[when_enters(&create_tapped_tokens(you(), &NEW_PLANET, 1))])
    .card()
    .creating(&[&NEW_PLANET]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
