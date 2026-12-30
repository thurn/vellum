// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning of Xinye {4}{R}{R}
//! Sorcery
//!
//! You destroy four lands you control, then target opponent destroys four lands they control. Then
//! Burning of Xinye deals 4 damage to each creature.
// End of the generated card header.

use crate::prelude::*;

// Neither player may choose a land with indestructible, which could not be destroyed.
const DESTRUCTIBLE_LAND: Filter = Filter::All(&[
    land(),
    Filter::Not(&Filter::Keywords(Keywords::INDESTRUCTIBLE)),
]);

pub static CARD: CardDef = Printed::BurningOfXinye
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: permanents_controlled_by(&Players::You, DESTRUCTIBLE_LAND),
                count: Amount::Fixed(4),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            destroy(those()),
            Effect::ChooseCards {
                player: target_player(),
                among: permanents_controlled_by(&target_player(), DESTRUCTIBLE_LAND),
                count: Amount::Fixed(4),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::Choose),
            },
            destroy(those()),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(creature())),
                amount: Amount::Fixed(4),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
