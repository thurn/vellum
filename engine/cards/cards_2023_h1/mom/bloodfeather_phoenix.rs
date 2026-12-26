// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodfeather Phoenix {1}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying
//! This creature can't block.
//! Whenever an instant or sorcery spell you control deals damage to an opponent or battle, you may
//! pay {R}. If you do, return this card from your graveyard to the battlefield. It gains haste
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "Whenever an instant or sorcery spell you control deals damage to an opponent or battle": a
/// spell is an object on the stack.
const BURNED: Trigger = Trigger::deals_damage(
    Subject::A(Filter::All(&[
        Filter::InZone(Zone::Stack),
        instant_or_sorcery(),
        yours(),
    ])),
    Dealing::Any,
    DealtTo::PlayerOrBattle,
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::BloodfeatherPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&BURNED)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{R}")),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        return_to_battlefield(this()),
                        modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::EndOfTurn,
                        ),
                    ]),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHOENIX: &str = Card::BloodfeatherPhoenix;
    const BOLT: &str = Card::LightningBolt;
    const SIEGE: &str = Card::InvasionOfZendikar;
    const THUNDER: &str = Card::ResoundingThunder;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bloodfeather Phoenix returns with haste after your spell damages a battle")
            .interaction(&[SIEGE, BOLT])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .permanents(
                P0,
                &[Permanent::new(SIEGE).counters(CounterKind::Defense, 5)],
            )
            .hand(P0, &[BOLT])
            .graveyard(P0, &[PHOENIX])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(SIEGE),
                Resolve,
                ME.counters(SIEGE, CounterKind::Defense, 2),
                stack(1),
                Resolve,
                ME.yes(),
                ME.controls(PHOENIX, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PHOENIX),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        Scenario::new("Bloodfeather Phoenix stays when your spell damages you")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .hand(P0, &[BOLT])
            .graveyard(P0, &[PHOENIX])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                stack(0),
                ME.life(17),
                ME.has(Zone::Graveyard, PHOENIX, 1),
            ]),
        Scenario::new("Bloodfeather Phoenix stays when a cycled card that is no spell does damage")
            .interaction(&[THUNDER])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[THUNDER])
            .library(P0, &[Card::Island])
            .graveyard(P0, &[PHOENIX])
            .actions(&[
                ME.activates(THUNDER, 1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
                stack(1),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, PHOENIX, 1),
            ]),
    ];
}
