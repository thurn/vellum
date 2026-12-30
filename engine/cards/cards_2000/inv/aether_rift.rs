// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Rift {1}{R}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, discard a card at random. If you discard a creature card this
//! way, return it from your graveyard to the battlefield unless any player pays 5 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherRift
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            discard_at_random(you(), Amount::Fixed(1)),
            if_then(
                Condition::Is(Objects::Discarded, creature()),
                &unless_any(
                    &return_to_battlefield(matching(
                    &Objects::Discarded,
                    Filter::InZone(Zone::Graveyard),
                )),
                    each_player(),
                    Cost::part(&CostPart::Life(5)),
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
