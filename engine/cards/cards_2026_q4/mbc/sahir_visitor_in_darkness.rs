// Generated from the card store by `just card header`: notes go below the end marker.
//! Sahir, Visitor in Darkness {1}{B}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Eminence — At the beginning of your upkeep, Sahir deals 1 damage to you. This ability triggers
//! only if Sahir is in the command zone or on the battlefield.
//! Whenever a source you control deals exactly 1 damage to you and whenever a spell or ability you
//! control causes you to lose exactly 1 life, put a +1/+1 counter on Sahir. If this is the second
//! time this ability has resolved this turn, draw a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a source you control deals exactly 1 damage to you and whenever a spell or ability you
/// control causes you to lose exactly 1 life".
const ONE_DAMAGE_OR_LIFE: Trigger =
    Trigger::deals_exactly_to_player(Subject::A(Filter::Whose(&Players::You)), 1, Players::You)
        .also(&const { Trigger::effect_loses_exact_life(Players::You, Players::You, 1) });

pub static CARD: CardDef = Printed::SahirVisitorInDarkness
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1))
            .triggers_while(&Condition::EMINENT)
            .eminence(),
        Ability::triggered(&ONE_DAMAGE_OR_LIFE).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(2),
                ),
                &draw(you(), 1),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAHIR: &str = Card::SahirVisitorInDarkness;
    const ARENA: &str = Card::PhyrexianArena;
    const DELTA: &str = Card::PollutedDelta;
    const WHISPER: &str = Card::NightsWhisper;

    /// P0's upkeep, with Sahir on the battlefield.
    const UPKEEP: Scenario = Scenario::new("upkeep")
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[SAHIR]);

    pub const SCENARIOS: &[Scenario] = &[
        // The player loses 1 life to the damage, but the source causes that, not the ability.
        UPKEEP
            .titled("Sahir's 1 damage triggers it once, not again for the 1 life lost to it")
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.life(19),
                stack(1),
                Resolve,
                stack(0),
                ME.counters(SAHIR, CounterKind::PlusOne, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        UPKEEP
            .titled("1 damage and 1 life lost in one turn resolve Sahir's ability twice")
            .interaction(&[ARENA])
            .battlefield(P0, &[SAHIR, ARENA])
            .library(P0, &[Card::Island; 4])
            .actions(&[
                ME.chooses(DecisionKind::TriggerOrder, SAHIR),
                Resolve,
                stack(2),
                Resolve,
                stack(1),
                ME.counters(SAHIR, CounterKind::PlusOne, 1),
                Resolve,
                stack(1),
                Resolve,
                stack(0),
                ME.life(18),
                ME.counters(SAHIR, CounterKind::PlusOne, 2),
                ME.has_cards(Zone::Hand, 2),
            ]),
        Scenario::new("life paid for a cost doesn't trigger Sahir")
            .interaction(&[DELTA])
            .battlefield(P0, &[SAHIR, DELTA])
            .library(P0, &[Card::Swamp])
            .actions(&[ME.activates(DELTA, 0), ME.life(19), stack(1)]),
        // Bloodbraid Elf's ability has the player cast the spell, but what they pay is its cost.
        Scenario::new("life paid for a spell cast by an ability doesn't trigger Sahir")
            .interaction(&[Card::BloodbraidElf, Card::ToxicDeluge])
            .battlefield(
                P0,
                &[
                    SAHIR,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::BloodbraidElf])
            .library(P0, &[Card::ToxicDeluge, Card::Island])
            .actions(&[
                ME.casts(Card::BloodbraidElf),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::ToxicDeluge),
                ME.x(1),
                ME.life(19),
                Resolve,
                ME.counters(SAHIR, CounterKind::PlusOne, 0),
                ME.pt(SAHIR, 2, 2),
            ]),
        Scenario::new("losing 2 life doesn't trigger Sahir")
            .interaction(&[WHISPER])
            .battlefield(P0, &[SAHIR, Card::Swamp, Card::Swamp])
            .hand(P0, &[WHISPER])
            .actions(&[ME.casts(WHISPER), Resolve, ME.life(18), stack(0)]),
        Scenario::new("Sahir deals 1 damage to its owner from the command zone")
            .format(GameFormat::Commander)
            .at(2, P1, TurnStep::PostcombatMain)
            .command_zone(P0, &[SAHIR])
            .command_zone(P1, &[Prop::Vanilla])
            .life(P0, 40)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.life(39),
                stack(0),
            ]),
        // It triggers only from those two zones, but doesn't look again as it resolves.
        UPKEEP
            .titled("Sahir's damage is dealt even if Sahir has died since it triggered")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[SAHIR, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Murder])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Graveyard, SAHIR, 1),
                Resolve,
                ME.life(19),
                stack(0),
            ]),
    ];
}
