// Generated from the card store by `just card header`: notes go below the end marker.
//! Beamsplitter Mage {U}{R}
//! Creature — Vedalken Wizard, 2/2
//!
//! Whenever you cast an instant or sorcery spell that targets only this creature, if you control
//! one or more other creatures that spell could target, choose one of those creatures. Copy that
//! spell. The copy targets the chosen creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AIMED_HERE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: true,
        },
    ]),
);

/// "Other creatures you control that spell could target".
const ALSO_TARGETABLE: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
])));

static COPY: Effect = Effect::OnStack(StackEffect::CopyTargeting {
    of: Objects::TriggeredOn,
    to: Objects::Those,
});

pub static CARD: CardDef = Printed::BeamsplitterMage
    .abilities(&[Ability::triggered(&AIMED_HERE)
        .only_if(&Condition::Compare(
            Amount::Count(&ALSO_TARGETABLE),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            choose(you(), ALSO_TARGETABLE, Prompt::new(Purpose::Choose).most(1)),
            COPY,
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGE: &str = Card::BeamsplitterMage;
    const GROWTH: &str = Card::GiantGrowth;
    const SNARE: &str = Card::SelectiveSnare;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling: "If Beamsplitter Mage leaves the battlefield or becomes an illegal target ...
        // that spell is still copied". The countered spell is read as it last was.
        Scenario::new("Beamsplitter Mage copies a countered spell")
            .interaction(&[GROWTH])
            .battlefield(P0, &[MAGE, Prop::Vanilla, Card::Forest])
            .hand(P0, &[GROWTH])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(MAGE),
                stack(2),
                THEM.casts(Card::Counterspell),
                Resolve,
                Resolve,
                ME.pt(MAGE, 2, 2),
                ME.pt(Prop::Vanilla, 5, 4),
            ]),
        // The creature type chosen for the spell says what else it could target, and its copy
        // keeps that choice.
        Scenario::new("Beamsplitter Mage copies Selective Snare onto another Wizard")
            .interaction(&[SNARE, Card::GoblinWizard])
            .battlefield(
                P0,
                &[
                    MAGE,
                    Card::GoblinWizard,
                    Card::RagingGoblin,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[SNARE])
            .actions(&[
                ME.casts(SNARE),
                ME.x(1),
                ME.chooses_named("Wizard"),
                ME.targets(MAGE),
                stack(2),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::GoblinWizard, 1),
                ME.controls(Card::RagingGoblin, 1),
                Resolve,
                ME.has(Zone::Hand, MAGE, 1),
            ]),
        Scenario::new("Beamsplitter Mage does not trigger where no other Vedalken is")
            .interaction(&[SNARE, Card::GoblinWizard])
            .battlefield(P0, &[MAGE, Card::GoblinWizard, Card::Island, Card::Island])
            .hand(P0, &[SNARE])
            .actions(&[
                ME.casts(SNARE),
                ME.x(1),
                ME.chooses_named("Vedalken"),
                stack(1),
            ]),
    ];
}
