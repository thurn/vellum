// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpentine Basilisk {2}{G}{G}
//! Creature — Basilisk, 2/3
//!
//! Whenever this creature deals combat damage to a creature, destroy that creature at end of
//! combat.
//! Morph {1}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentineBasilisk
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{G}{G}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
