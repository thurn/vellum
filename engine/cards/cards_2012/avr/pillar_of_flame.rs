// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar of Flame {R}
//! Sorcery
//!
//! Pillar of Flame deals 2 damage to any target. If a creature dealt damage this way would die this
//! turn, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarOfFlame
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pillar of Flame exiles a soulbond creature it kills")
                .interaction(&[Card::LightningMauler, Card::WarmindInfantry])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::LightningMauler, Card::Mountain])
                .hand(P0, &[Card::PillarOfFlame])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::WarmindInfantry])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::cast(P0, Card::PillarOfFlame),
                    Action::choose(P0, DecisionKind::Target, Card::WarmindInfantry),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, Card::LightningMauler),
                    Action::choose(P1, DecisionKind::Blocker, Card::WarmindInfantry),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::LightningMauler,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::WarmindInfantry,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 0,
                    }),
                ]),
        ];
}
