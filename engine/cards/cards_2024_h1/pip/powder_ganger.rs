// Generated from the card store by `just card header`: notes go below the end marker.
//! Powder Ganger {2}{R}
//! Creature — Human Rogue, 2/2
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! When this creature enters, destroy up to one target artifact.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowderGanger
    .casting(&[CastingOption::squad(mana("{2}"))])
    .abilities(&[
        Ability::SQUAD,
        when_enters(&destroy(target())).target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GANGER: &str = Card::PowderGanger;

    pub const SCENARIOS: &[Scenario] = &[
        // Paid twice: the Ganger and two token copies, entering together. The first trigger
        // destroys the one artifact, so the tokens' triggers find none to target.
        Scenario::new("Powder Ganger with squad paid twice is three Gangers")
            .battlefield(P0, &[Card::Mountain; 7])
            .battlefield(P1, &[Prop::Artifact])
            .hand(P0, &[GANGER])
            .actions(&[
                ME.casts(GANGER),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.tapped(Card::Mountain, 7),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, GANGER),
                ME.target_count(1),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.controls(GANGER, 3),
                THEM.has(Zone::Graveyard, Prop::Artifact, 1),
            ]),
        // Unpaid: one Ganger and one destroy trigger.
        Scenario::new("Powder Ganger with squad unpaid is one Ganger")
            .battlefield(P0, &[Card::Mountain; 7])
            .battlefield(P1, &[Prop::Artifact; 3])
            .hand(P0, &[GANGER])
            .actions(&[
                ME.casts(GANGER),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.controls(GANGER, 1),
                THEM.has(Zone::Graveyard, Prop::Artifact, 1),
                ME.tapped(Card::Mountain, 3),
            ]),
        // "Destroy" lets a regeneration shield save the artifact creature.
        Scenario::new("Powder Ganger's destroy lets an artifact creature regenerate")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Prop::ColorlessCreature,
                ],
            )
            .hand(P0, &[GANGER, Prop::Regeneration])
            .actions(&[
                ME.casts(Prop::Regeneration),
                ME.casts(GANGER),
                Resolve,
                ME.target_count(1),
                ME.controls(Prop::ColorlessCreature, 1),
                ME.tapped(Prop::ColorlessCreature, 1),
            ]),
        // Bolted in response to its squad trigger, the Ganger has left, and the token copy is
        // still made, as it last existed.
        Scenario::new("Powder Ganger killed before squad resolves still makes its token")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain; 5])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[GANGER])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts(GANGER),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, GANGER),
                THEM.casts(Card::LightningBolt),
                THEM.targets(GANGER),
                Resolve,
                ME.has(Zone::Graveyard, GANGER, 1),
                Resolve,
                Resolve,
                ME.controls(GANGER, 1),
            ]),
        // Countered, the Ganger never enters, so no squad trigger makes tokens.
        Scenario::new("Countered Powder Ganger makes no tokens")
            .battlefield(P0, &[Card::Mountain; 7])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[GANGER])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(GANGER),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                THEM.casts(Card::Counterspell),
                ME.controls(GANGER, 0),
                ME.has(Zone::Graveyard, GANGER, 1),
            ]),
    ];
}
