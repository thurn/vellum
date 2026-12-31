// Generated from the card store by `just card header`: notes go below the end marker.
//! Barreling Attack {2}{R}{R}
//! Instant
//!
//! Target creature gains trample until end of turn. When that creature becomes blocked this turn,
//! it gets +1/+1 until end of turn for each creature blocking it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::InCombatWith(CombatSide::Blocking, &carried_object()),
])));

pub static CARD: CardDef = Printed::BarrelingAttack
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::BecomesBlocked { by: None },
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .next_this_turn(),
        )
        .effect(&modify(
            carried_object(),
            &[Modification::plus_pt_by(&BLOCKERS, &BLOCKERS)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ATTACK: &str = Card::BarrelingAttack;
    const WURM: &str = Card::CrawWurm;
    const BEARS: &str = Card::GrizzlyBears;
    const PIKER: &str = Card::GoblinPiker;
    const LANDS: [&str; 7] = [
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Plains,
        Card::Plains,
        WURM,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature blocked by two gets +2/+2")
            .battlefield(P0, &LANDS)
            .hand(P0, &[ATTACK])
            .battlefield(P1, &[BEARS, PIKER])
            .actions(&[
                ME.casts(ATTACK),
                ME.targets(WURM),
                Resolve,
                ME.passes(),
                ME.attacks_with(WURM),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                THEM.chooses(DecisionKind::Blocker, PIKER),
                Resolve,
                ME.pt(WURM, 8, 6),
            ]),
        Scenario::new("Cast after blockers, it gives trample alone")
            .battlefield(P0, &LANDS)
            .hand(P0, &[ATTACK])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(WURM),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                ME.casts(ATTACK),
                ME.targets(WURM),
                Resolve,
                ME.pt(WURM, 6, 4),
            ]),
        Scenario::new("A block made by an effect gives +0/+0")
            .interaction(&[Card::CurtainOfLight])
            .battlefield(P0, &LANDS)
            .hand(P0, &[ATTACK, Card::CurtainOfLight])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(ATTACK),
                ME.attacks_with(WURM),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.casts(Card::CurtainOfLight),
                ME.pt(WURM, 6, 4),
                // With trample and no blockers, all its damage goes to the player.
                THEM.life(14),
            ]),
    ];
}
