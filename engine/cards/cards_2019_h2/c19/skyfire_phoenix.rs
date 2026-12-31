// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyfire Phoenix {2}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying, haste
//! When you cast your commander, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_COMMANDER: Filter = Filter::All(&[Filter::Commander, Filter::Owned(&Players::You)]);

pub static CARD: CardDef = Printed::SkyfirePhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, YOUR_COMMANDER))
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Casting a partner commander returns Skyfire Phoenix from the graveyard")
                .interaction(&[
                    Card::ThrasiosTritonHero,
                    Card::IshaiOjutaiDragonspeaker,
                    Card::TropicalIsland,
                ])
                .at(1, P0, TurnStep::PrecombatMain)
                .format(GameFormat::Commander)
                .battlefield(
                    P0,
                    &[
                        Card::TropicalIsland,
                        Card::TropicalIsland,
                        Card::TropicalIsland,
                        Card::TropicalIsland,
                    ],
                )
                .graveyard(P0, &[Card::SkyfirePhoenix])
                .command_zone(
                    P0,
                    &[Card::IshaiOjutaiDragonspeaker, Card::ThrasiosTritonHero],
                )
                .command_zone(P1, &[Prop::Vanilla])
                .actions(&[
                    Action::cast(P0, Card::ThrasiosTritonHero),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::ThrasiosTritonHero,
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::SkyfirePhoenix,
                        count: 1,
                    }),
                ]),
        ];
}
