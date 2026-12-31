// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowing One {2}{G}
//! Creature — Zombie Mutant, 2/2
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, they get four rad counters.
//! Whenever a player mills a nonland card, you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GlowingOne
        .keywords(Keywords::DEATHTOUCH)
        .abilities(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&add_player_counters(that_player(), CounterKind::Rad, 4)),
            Ability::triggered(&const { Trigger::mills(Players::EachPlayer, nonland(), false) })
                .effect(&gain_life(you(), 1)),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Glowing One gains life when an opponent mills a nonland card")
                .interaction(&[Card::StitchersSupplier, Card::Taiga, Card::GoblinPiker])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::GlowingOne])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::Swamp])
                .library(
                    P1,
                    &[
                        Card::StitchersSupplier,
                        Card::Taiga,
                        Card::Taiga,
                        Card::GoblinPiker,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P1, Card::StitchersSupplier),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 3,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 21,
                    }),
                ]),
        ];
}
