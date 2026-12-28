// Generated from the card store by `just card header`: notes go below the end marker.
//! Daniels, Temporal Agent {2}{B/G}{B/G}
//! Legendary Creature — Human Advisor, 3/1
//!
//! When Daniels enters, return target creature card from your graveyard to your hand.
//! {2}, Put this card from your graveyard on the bottom of your library: You gain 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanielsTemporalAgent
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::BOTTOM]))
            .in_graveyard()
            .effect(&gain_life(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::DanielsTemporalAgent;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Daniels goes from the graveyard to the bottom of the library for 2 life",
            )
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .graveyard(P0, &[SELF])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.activates(SELF, 1),
                ME.has(Zone::Graveyard, SELF, 0),
                Resolve,
                ME.life(22),
                ME.library_top(&[Card::Island, Card::Forest, SELF]),
            ]),
        ];
}
