// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulcaller's Accomplice {1}{B}
//! Creature — Human Rogue, 2/2
//!
//! {3}{B}, Exile this card from your graveyard: Create a 2/2 black Zombie creature token. Activate
//! only as a sorcery.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Ghoulcaller's Accomplice
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::GhoulcallersAccomplice
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
