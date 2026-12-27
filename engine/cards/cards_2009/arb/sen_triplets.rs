// Generated from the card store by `just card header`: notes go below the end marker.
//! Sen Triplets {2}{W}{U}{B}
//! Legendary Artifact Creature — Human Wizard, 3/3
//!
//! At the beginning of your upkeep, choose target opponent. This turn, that player can't cast
//! spells or activate abilities and plays with their hand revealed. You may play lands and cast
//! spells from that player's hand this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn this_turn(rule: &'static RuleChange) -> Effect {
    change_rule(rule, Duration::EndOfTurn)
}

pub static CARD: CardDef = Printed::SenTriplets
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                this_turn(&RuleChange {
                    players: target_player(),
                    what: Governed::CastSpells(Filter::Any),
                    when: When::Never,
                }),
                this_turn(&RuleChange {
                    players: target_player(),
                    what: Governed::ActivateAbilities {
                        sources: AbilitySources::Any,
                        mana_abilities: true,
                    },
                    when: When::Never,
                }),
                this_turn(&RuleChange {
                    players: target_player(),
                    what: Governed::Player(PlayerRules::HAND_REVEALED),
                    when: When::AsUsual,
                }),
                this_turn(&RuleChange {
                    players: Players::You,
                    what: Governed::PlayFromHandOf {
                        opponent: target_player(),
                    },
                    when: When::AsUsual,
                }),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASE: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::End)
        .battlefield(
            P0,
            &[
                Card::SenTriplets,
                Card::Island,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Swamp; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("play a land and cast a spell from the opponent's hand, which goes to its owner's graveyard")
            .interaction(&[Card::LightningBolt])
            .hand(P1, &[Card::Forest, Card::LightningBolt])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                THEM.has(Zone::Graveyard, Card::LightningBolt, 1),
            ]),
        BASE.titled("a creature cast from the opponent's hand enters under its caster's control")
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        BASE.titled("the opponent can neither cast spells nor activate abilities that turn")
            .interaction(&[Card::LightningBolt, Card::ProdigalSorcerer])
            .battlefield(P1, &[Card::Mountain, Card::ProdigalSorcerer])
            .hand(P0, &[Prop::Vanilla])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                // They may still act in response.
                THEM.deciding(DecisionKind::Priority, 3),
                THEM.passes(),
                advance_to(3, TurnStep::PrecombatMain),
                // They are not asked whether to respond to the next spell.
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
