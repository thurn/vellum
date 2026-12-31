// Generated from the card store by `just card header`: notes go below the end marker.
//! Accursed Witch {3}{B}
//! Creature — Human Shaman, 4/2
//!
//! Spells your opponents cast that target this creature cost {1} less to cast.
//! When this creature dies, return it to the battlefield transformed under your control attached to
//! target opponent.
//!
//! Infectious Curse
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Spells you cast that target enchanted player cost {1} less to cast.
//! At the beginning of enchanted player's upkeep, that player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells [...] that target enchanted player".
const TARGETS_ENCHANTED_PLAYER: Filter = Filter::Targets {
    what: &Recipients::Players(Players::Enchanted),
    only: false,
};

pub static CARD: CardDef = card_with_shape(
    Card::AccursedWitch,
    PrintedShape::AccursedWitch,
    &[
        Printed::AccursedWitch.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::EachOpponent,
                targets_this(),
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::DIES)
                .target(&TargetSpec::opponent())
                .effect(&return_transformed_attached(
                    that_card_from_your_graveyard(),
                    you(),
                    Recipients::Players(target_player()),
                )),
        ]),
        Printed::InfectiousCurse.abilities(&[
            Ability::spell().target(&TargetSpec::player()),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                TARGETS_ENCHANTED_PLAYER,
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
                &sequence(&[lose_life(that_player(), 1), gain_life(you(), 1)]),
            ),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("test-thattargetsourceeffect-accursedwitch-canplaywithreduction")
            .titled("Grapeshot that targets Accursed Witch costs less")
            .interaction(&["Grapeshot"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .hand(P0, &["Grapeshot", "Mountain"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Accursed Witch"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: "Grapeshot",
                    available: false,
                }),
                Action::PlayLand {
                    player: P0,
                    card: "Mountain",
                },
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: "Grapeshot",
                    available: true,
                }),
                Action::cast(P0, "Grapeshot"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Grapeshot"),
                    count: 1,
                }),
            ]),
        Scenario::new("test-thattargetsourceeffect-accursedwitch-cantplayonprotection")
            .titled("Grapeshot is not reduced by an Accursed Witch with protection from red")
            .interaction(&["Grapeshot", "Sword of War and Peace"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Mountain"])
            .hand(P0, &["Grapeshot"])
            .library(P0, &["Island"; 20])
            .battlefield(
                P1,
                &[
                    "Accursed Witch",
                    "Sword of War and Peace",
                    "Plains",
                    "Plains",
                ],
            )
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: "Grapeshot",
                    available: true,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P1, "Sword of War and Peace", 2),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: "Grapeshot",
                    available: false,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
            ]),
        Scenario::new("test-thattargetenchantedplayer-infectiouscurse")
            .titled("Grapeshot costs less to target the player enchanted by Infectious Curse")
            .interaction(&["Grapeshot", "Lightning Bolt"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Accursed Witch", "Mountain"])
            .hand(P0, &["Lightning Bolt", "Grapeshot"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: "Grapeshot",
                    available: false,
                }),
                Action::cast(P0, "Lightning Bolt"),
                Action::choose(P0, DecisionKind::Target, "Accursed Witch"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Infectious Curse",
                    count: 1,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: "Grapeshot",
                    available: false,
                }),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: "Grapeshot",
                    available: true,
                }),
                Action::cast(P0, "Grapeshot"),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 21,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 6,
                    step: TurnStep::End,
                },
            ]),
    ];
}
