// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Caltrops {1}{W}
//! Creature — Wall, 2/1
//!
//! Defender (This creature can't attack.)
//! Whenever this creature blocks a creature, if at least one other Wall creature is blocking that
//! creature and no non-Wall creatures are blocking that creature, this creature gains banding until
//! end of turn. (If any creatures with banding you control are blocking a creature, you divide that
//! creature's combat damage, not its controller, among any of the creatures it's being blocked by.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// The attacker is the creature the trigger is about, so both checks of the intervening "if"
// read what else blocks it.
static ONLY_WALLS_BLOCK_IT: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Wall),
            Filter::InCombatWith(CombatSide::Blocking, &Objects::TriggeredOn),
        ])))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Wall)),
            Filter::InCombatWith(CombatSide::Blocking, &Objects::TriggeredOn),
        ]))),
        Comparison::Equal,
        Amount::Fixed(0),
    ),
]);

pub static CARD: CardDef = Printed::WallOfCaltrops
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .only_if(&ONLY_WALLS_BLOCK_IT)
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::BANDING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CALTROPS: &str = Card::WallOfCaltrops;
    const STONE: &str = Card::WallOfStone;
    const GLARE: &str = Card::WallOfGlare;

    pub const SCENARIOS: &[Scenario] = &[
        // With only Walls blocking, the Caltrops gains banding, so its controller divides the
        // attacker's damage. Benalish Hero in the library prints banding.
        Scenario::new("Wall of Caltrops with another Wall gains banding")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[STONE, Card::HillGiant, Card::BenalishHero])
            .battlefield(P0, &[CALTROPS, STONE])
            .battlefield(P1, &[Card::HillGiant])
            .library(P0, &[Card::BenalishHero])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Card::HillGiant),
                ME.chooses(DecisionKind::Blocker, CALTROPS),
                ME.chooses(DecisionKind::Blocker, STONE),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                THEM.passes(),
                ME.answers(DecisionKind::DamageDivision, Pick::Number { n: 0 }),
            ]),
        // Only what blocks "that creature" counts: the Wall of Glare also blocks the other
        // attacker, and a blocker of that one that is no Wall changes nothing.
        Scenario::new("Wall of Caltrops reads only the creature that it blocks")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[GLARE, Card::HillGiant])
            .battlefield(P0, &[CALTROPS, GLARE, Prop::Vanilla])
            .battlefield(P1, &[Card::HillGiant, Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Card::HillGiant),
                THEM.attacks_with(Prop::GreenCreature),
                ME.chooses(DecisionKind::Blocker, CALTROPS),
                ME.chooses(DecisionKind::BlockTarget, Card::HillGiant),
                ME.chooses(DecisionKind::Blocker, GLARE),
                ME.chooses(DecisionKind::BlockTarget, Card::HillGiant),
                ME.chooses(DecisionKind::Blocker, GLARE),
                ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
                ME.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
            ]),
        Scenario::new("Wall of Caltrops with a blocker that is not a Wall does not trigger")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[STONE, Card::HillGiant])
            .battlefield(P0, &[CALTROPS, STONE, Prop::Vanilla])
            .battlefield(P1, &[Card::HillGiant])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Card::HillGiant),
                ME.chooses(DecisionKind::Blocker, CALTROPS),
                ME.chooses(DecisionKind::Blocker, STONE),
                ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
            ]),
        Scenario::new("Wall of Caltrops blocking alone does not trigger")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[Card::HillGiant])
            .battlefield(P0, &[CALTROPS])
            .battlefield(P1, &[Card::HillGiant])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Card::HillGiant),
                ME.chooses(DecisionKind::Blocker, CALTROPS),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(0),
            ]),
    ];
}
