// Generated from the card store by `just card header`: notes go below the end marker.
//! Immovable Rod {W}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! Whenever this artifact becomes untapped, venture into the dungeon.
//! {3}{W}, {T}: For as long as this artifact remains tapped, another target permanent loses all
//! abilities and can't attack or block.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WHILE_TAPPED: Duration = Duration::WhileSource(SourceBound::TAPPED);

pub static CARD: CardDef = Printed::ImmovableRod
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::triggered(&Trigger::BECOMES_UNTAPPED).effect(&venture(you())),
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&sequence(&[
                modify(target(), &[Modification::LoseAllAbilities], WHILE_TAPPED),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::AttackOrBlock(target()),
                        when: When::Never,
                    },
                    WHILE_TAPPED,
                ),
            ])),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])
        .with_duration_first()])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROD: &str = Card::ImmovableRod;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the held creature can't block while the Rod stays tapped")
            .hand(P0, &[ROD])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Card::SerraAngel])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                ME.casts(ROD),
                Resolve,
                ME.activates(ROD, 2),
                ME.targets(Card::SerraAngel),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        Scenario::new("untapping the Rod releases the held creature and ventures")
            .hand(P0, &[ROD])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Card::SerraAngel])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                ME.casts(ROD),
                Resolve,
                ME.activates(ROD, 2),
                ME.targets(Card::SerraAngel),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(ROD, 0),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.done_picking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Card::SerraAngel),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
