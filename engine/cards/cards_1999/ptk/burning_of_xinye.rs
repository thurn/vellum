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

    pub const SCENARIOS: &[Scenario] = &[
        // P0 destroys four of six Mountains first; P1, with only three lands, loses all of them.
        // Then 4 damage kills the creature.
        Scenario::new("Burning of Xinye: four of yours, then all three of theirs")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::BurningOfXinye])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Prop::Vanilla],
            )
            .actions(&[
                ME.casts(Card::BurningOfXinye),
                Resolve,
                ME.picks(Card::Mountain),
                ME.picks(Card::Mountain),
                ME.picks(Card::Mountain),
                ME.picks(Card::Mountain),
                ME.controls(Card::Mountain, 2),
                THEM.controls(Card::Island, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
