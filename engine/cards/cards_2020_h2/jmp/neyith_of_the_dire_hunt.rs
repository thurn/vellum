// Generated from the card store by `just card header`: notes go below the end marker.
//! Neyith of the Dire Hunt {2}{G}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Whenever one or more creatures you control fight or become blocked, draw a card.
//! At the beginning of combat on your turn, you may pay {2}{R/G}. If you do, double target
//! creature's power until end of turn. That creature must be blocked this combat if able. ({R/G}
//! can be paid with either {R} or {G}.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static BECOME_BLOCKED: Trigger = Trigger::of(
    TriggerEvent::BecomesBlocked { by: None },
    Subject::A(creature_you_control()),
)
.batched();

const FIGHT_OR_BECOME_BLOCKED: Trigger =
    Trigger::of(TriggerEvent::Fights, Subject::A(creature_you_control()))
        .batched()
        .also(&BECOME_BLOCKED);

const DOUBLE_ITS_POWER: Effect = modify(
    target(),
    &[Modification::MultiplyPt {
        factor: 2,
        power: true,
        toughness: false,
    }],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::NeyithOfTheDireHunt
    .abilities(&[
        Ability::triggered(&FIGHT_OR_BECOME_BLOCKED).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{R/G}")),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        DOUBLE_ITS_POWER,
                        change_rule(
                            &RuleChange {
                                players: Players::You,
                                what: Governed::MustBeBlocked(target()),
                                when: When::AsUsual,
                            },
                            Duration::EndOfCombat,
                        ),
                    ]),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEYITH: &str = Card::NeyithOfTheDireHunt;
    const FOREST: &str = Card::Forest;
    const PREY: &str = Card::PreyUpon;
    const FEUD: &str = Card::BloodFeud;
    const CURTAIN: &str = Card::CurtainOfLight;

    pub const SCENARIOS: &[Scenario] = &[
        // Two events of two pairs: each attacker becomes blocked, and one of them twice.
        Scenario::new("Neyith draws one card for a block that three of your creatures meet")
            .battlefield(P0, &[NEYITH, Prop::Vanilla, Prop::GreenCreature])
            .library(P0, &[FOREST, FOREST, FOREST])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.targets(NEYITH),
                Resolve,
                ME.passes(),
                ME.attacks_with(NEYITH),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, NEYITH),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, FOREST, 1),
            ]),
        Scenario::new("Neyith draws one card as two of your creatures fight each other")
            .interaction(&[FEUD])
            .battlefield(
                P0,
                &[
                    NEYITH,
                    Prop::GreenWhiteCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[FEUD])
            .library(P0, &[FOREST, FOREST, FOREST])
            .actions(&[
                ME.casts(FEUD),
                ME.targets(NEYITH),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, FOREST, 1),
            ]),
        // The creature you control fought, whoever had it fight.
        Scenario::new("Neyith draws for a fight an opponent starts, and theirs does not draw")
            .interaction(&[PREY])
            .battlefield(P0, &[NEYITH])
            .library(P0, &[FOREST, FOREST])
            .battlefield(P1, &[Prop::GreenWhiteCreature, FOREST])
            .library(P1, &[Card::Island, Card::Island])
            .hand(P1, &[PREY])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(PREY),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, FOREST, 1),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Neyith draws again when a spell makes another attacker blocked")
            .interaction(&[CURTAIN])
            .battlefield(
                P0,
                &[
                    NEYITH,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[CURTAIN])
            .library(P0, &[FOREST, FOREST, FOREST, FOREST])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.targets(NEYITH),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, FOREST, 1),
                ME.casts(CURTAIN),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, FOREST, 3),
            ]),
        Scenario::new("Neyith doubles a creature's power, and it must be blocked this combat")
            .battlefield(
                P0,
                &[NEYITH, Prop::GreenWhiteCreature, FOREST, FOREST, FOREST],
            )
            .library(P0, &[FOREST, FOREST])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                ME.yes(),
                ME.pt(Prop::GreenWhiteCreature, 6, 3),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.done_attacking(),
                // The Sambar has to block it.
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("Neyith does nothing to a creature that is gone, and no cost is asked")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[NEYITH, Prop::Vanilla, FOREST, FOREST, FOREST])
            .library(P0, &[FOREST, FOREST])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                THEM.passes(),
                ME.targets(Prop::Vanilla),
                THEM.casts(Card::LightningBolt),
                THEM.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.pt(NEYITH, 3, 3),
            ]),
    ];
}
