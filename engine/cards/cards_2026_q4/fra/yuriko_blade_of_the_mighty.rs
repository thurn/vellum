// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuriko, Blade of the Mighty {3}{W}
//! Legendary Creature — Human Samurai, 2/3
//!
//! During combat, players can't cast spells or activate abilities that aren't mana abilities.
//! Whenever a creature you control attacks a player alone, it gains double strike until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "During combat".
const COMBAT: Condition = Condition::During {
    turn: None,
    point: TurnPoint::Phase(TurnPhase::Combat),
};

pub static CARD: CardDef = Printed::YurikoBladeOfTheMighty
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        })
        .only_if(&COMBAT),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities: false,
            },
            when: When::Never,
        })
        .only_if(&COMBAT),
        Ability::triggered(
            &const {
                Trigger::attacks_a_player_alone(
                    vellum_card::Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    Players::You,
                )
            },
        )
        .effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::ManaColor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "During combat a player can't cycle or cast a spell but can tap a land for mana",
        )
        .interaction(&[Card::StreetWraith, Card::DarkRitual])
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[Card::YurikoBladeOfTheMighty])
        .battlefield(P1, &[Card::Swamp])
        .hand(P1, &[Card::StreetWraith, Card::DarkRitual])
        .library(P1, &[Card::Island])
        .actions(&[
            ME.attacks_with(Card::YurikoBladeOfTheMighty),
            Resolve,
            ME.passes(),
            THEM.can_activate(Card::StreetWraith, false),
            THEM.activates(Card::Swamp, 0),
            THEM.mana(ManaColor::Black, 1),
            Action::assert(Assertion::CastAvailable {
                player: P1,
                zone: Zone::Hand,
                card: Card::DarkRitual,
                available: false,
            }),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            THEM.can_activate(Card::StreetWraith, true),
        ]),
        Scenario::new("Yuriko gives double strike to each creature attacking a player alone")
            .interaction(&[Card::PillarfieldOx])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .seats(4)
            .life(P0, 40)
            .battlefield(P0, &[Card::YurikoBladeOfTheMighty, Card::PillarfieldOx])
            .library(P0, &[Card::Island; 20])
            .life(P1, 40)
            .library(P1, &[Card::Island; 20])
            .life(P2, 40)
            .library(P2, &[Card::Island; 20])
            .life(P3, 40)
            .library(P3, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, Card::YurikoBladeOfTheMighty),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P3 }),
                Action::choose(P0, DecisionKind::Attacker, Card::PillarfieldOx),
                Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Action::choose(P0, DecisionKind::TriggerOrder, Card::YurikoBladeOfTheMighty),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P3,
                    life: 36,
                }),
                Action::assert(Assertion::Life {
                    player: P2,
                    life: 36,
                }),
            ]),
    ];
}
