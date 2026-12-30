// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaws, Relentless Predator {3}{R}{R}
//! Legendary Creature — Shark, 5/5
//!
//! Trample, haste
//! Whenever Jaws deals combat damage to a player, create that many Blood tokens. (They're artifacts
//! with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Whenever a noncreature artifact is sacrificed or destroyed, Jaws deals 1 damage to each
//! opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
use vellum_card::Subject;

const NONCREATURE_ARTIFACT: Subject = Subject::A(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Not(&Filter::Types(Types::CREATURE)),
]));

static DESTROYED: Trigger = Trigger::destroyed(NONCREATURE_ARTIFACT);

const SACRIFICED_OR_DESTROYED: Trigger =
    Trigger::sacrifices(Players::EachPlayer, NONCREATURE_ARTIFACT).also(&DESTROYED);

pub static CARD: CardDef = Printed::JawsRelentlessPredator
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &BLOOD, Amount::Carried, Arrival::NONE),
        ),
        Ability::triggered(&SACRIFICED_OR_DESTROYED).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card()
    .creating(&[&BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JAWS: &str = Card::JawsRelentlessPredator;
    const BLOOD: &str = "Blood Token";
    const JAR: &str = Card::WeldingJar;
    const SHATTER: &str = Card::Shatter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jaws creates a Blood for each damage, and each one sacrificed deals 1")
            .battlefield(P0, &[JAWS, Card::Mountain])
            .hand(P0, &[Card::Forest])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.passes(),
                ME.attacks_with(JAWS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.controls(BLOOD, 5),
                ME.activates(BLOOD, 0),
                stack(2),
                Resolve,
                THEM.life(14),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                ME.controls(BLOOD, 4),
            ]),
        Scenario::new("Jaws deals 1 damage to each opponent for an artifact a spell destroys")
            .seats(4)
            .interaction(&[SHATTER])
            .battlefield(P0, &[JAWS, Card::Mountain, Card::Mountain])
            .battlefield(P2, &[Prop::Artifact])
            .hand(P0, &[SHATTER])
            .actions(&[
                ME.casts(SHATTER),
                Resolve,
                stack(1),
                Resolve,
                ME.life(20),
                Player(P1).life(19),
                Player(P2).life(19),
                Player(P3).life(19),
            ]),
        // The Jar is sacrificed, and the artifact it regenerates is not destroyed.
        Scenario::new("Jaws triggers for the sacrificed Jar and not for what it regenerates")
            .interaction(&[SHATTER, JAR])
            .battlefield(P0, &[JAWS])
            .battlefield(P1, &[JAR, Prop::Artifact, Card::Mountain, Card::Mountain])
            .hand(P1, &[SHATTER])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.activates(JAR, 0),
                THEM.targets(Prop::Artifact),
                stack(2),
                Resolve,
                Resolve,
                THEM.life(19),
                THEM.casts(SHATTER),
                Resolve,
                stack(0),
                THEM.controls(Prop::Artifact, 1),
                THEM.life(19),
            ]),
        Scenario::new("An artifact creature that dies does not trigger Jaws")
            .interaction(&[SHATTER])
            .battlefield(P0, &[JAWS])
            .battlefield(
                P1,
                &[Prop::ColorlessCreature, Card::Mountain, Card::Mountain],
            )
            .hand(P1, &[SHATTER])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(SHATTER),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::ColorlessCreature, 1),
                stack(0),
                THEM.life(20),
            ]),
        Scenario::new("Jaws triggers for each of the artifacts destroyed together")
            .interaction(&[Card::Shatterstorm, JAR])
            .battlefield(
                P0,
                &[
                    JAWS,
                    Prop::Artifact,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[JAR, Prop::ColorlessCreature])
            .hand(P0, &[Card::Shatterstorm])
            .actions(&[
                ME.casts(Card::Shatterstorm),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, JAWS),
                stack(2),
                Resolve,
                Resolve,
                THEM.life(18),
            ]),
    ];
}
