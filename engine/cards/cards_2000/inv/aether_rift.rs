// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Rift {1}{R}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, discard a card at random. If you discard a creature card this
//! way, return it from your graveyard to the battlefield unless any player pays 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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

    // A creature card discarded into exile is not in the graveyard to be returned.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new("a creature card exiled instead stays")
        .interaction(&[Card::RestInPeace])
        .permanents(
            P0,
            &[
                Permanent::new(Card::AetherRift),
                Permanent::new(Card::RestInPeace),
            ],
        )
        .hand(P0, &[Prop::Vanilla])
        .at(1, P1, TurnStep::End)
        .actions(&[
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::Resolve,
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: None,
                count: 1,
            }),
        ])];
}
