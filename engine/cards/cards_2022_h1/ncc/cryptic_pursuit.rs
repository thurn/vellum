// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Pursuit {2}{U}{R}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell from your hand, manifest the top card of your
//! library. (Put that card onto the battlefield face down as a 2/2 creature. Turn it face up any
//! time for its mana cost if it's a creature card.)
//! Whenever a face-down creature you control dies, exile it if it's an instant or sorcery card. You
//! may cast that card until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const FACE_DOWN: Filter = Filter::All(&[creature(), yours(), Filter::FaceDown]);
/// The card that the creature became in its owner's graveyard, read there as its face-up self.
const IT: Objects = Objects::TriggeredOnIn(Zone::Graveyard);

pub static CARD: CardDef = Printed::CrypticPursuit
    .abilities(&[
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            instant_or_sorcery(),
            Zone::Hand,
        ))
        .effect(&Effect::manifest_top(&Players::You, 1)),
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, Subject::A(FACE_DOWN))).effect(
            &if_then(
                Condition::Is(IT, instant_or_sorcery()),
                &sequence(&[
                    exile(IT),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN,
                    ),
                ]),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PURSUIT: &str = Card::CrypticPursuit;

    /// The Sorcery cast from the hand manifests `top`, which then dies as it blocks on turn 2.
    const fn manifests(title: &'static str, library: &'static [&'static str]) -> Scenario {
        Scenario::new(title)
            .battlefield(P0, &[PURSUIT, Card::Plains, Card::Island, Card::Island])
            .hand(P0, &[Prop::Regeneration])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .library(P0, library)
            .library(P1, &[Card::Island; 9])
    }

    pub const SCENARIOS: &[Scenario] = &[
        manifests(
            "Cryptic Pursuit lets the sorcery that died face down be cast on the next turn",
            &[Prop::Sorcery, Card::Island, Card::Island, Card::Island],
        )
        .actions(&[
            ME.casts(Prop::Regeneration),
            Resolve,
            Resolve,
            ME.face_down(Prop::Sorcery, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::GreenWhiteCreature),
            ME.chooses(DecisionKind::Blocker, Prop::Sorcery),
            advance_to(2, TurnStep::CombatDamage),
            Resolve,
            ME.has(Zone::Exile, Prop::Sorcery, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(Prop::Sorcery),
            Resolve,
            THEM.controls(Prop::GreenWhiteCreature, 0),
            // It was not cast from the hand, so it manifests nothing.
            ME.has(Zone::Graveyard, Prop::Sorcery, 1),
            stack(0),
        ]),
        manifests(
            "Cryptic Pursuit leaves a creature card that died face down in the graveyard",
            &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
        )
        .actions(&[
            ME.casts(Prop::Regeneration),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(Prop::GreenWhiteCreature),
            ME.passes(),
            ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
            advance_to(2, TurnStep::CombatDamage),
            Resolve,
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ]),
    ];
}
