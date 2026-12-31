// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainer, Nightmare Adept {2}{B}{R}
//! Legendary Creature — Human Minion, 3/2
//!
//! Discard a card: You may cast a creature spell from your graveyard this turn. Activate only once
//! each turn.
//! Whenever a nontoken creature you control enters, if you didn't cast it from your hand, it gains
//! haste until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static CREATURE_FROM_GRAVEYARD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastOnceFromGraveyard {
        spells: creature(),
        enters_with: None,
        changed: &[],
    },
    when: When::AsUsual,
};

/// "If you didn't cast it from your hand".
static NOT_CAST_FROM_HAND: Condition =
    Condition::Not(&Condition::CastFrom(Objects::TriggeredOn, Zone::Hand));

pub static CARD: CardDef = Printed::ChainerNightmareAdept
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&Effect::ChangeRule {
                rule: &CREATURE_FROM_GRAVEYARD,
                duration: Duration::EndOfTurn,
            })
            .once_each_turn(),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[nontoken(), creature(), yours()])),
        ))
        .only_if(&NOT_CAST_FROM_HAND)
        .effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::UntilYourNextTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A Feral Maaka reanimated from an opponent's graveyard attacks with haste under Chainer",
    )
    .interaction(&[Card::Reanimate])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::ChainerNightmareAdept, Card::Swamp])
    .hand(P0, &[Card::Reanimate])
    .library(P0, &[Card::Island; 20])
    .graveyard(P1, &[Card::FeralMaaka])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::Reanimate),
        Action::choose(P0, DecisionKind::Attacker, Card::FeralMaaka),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::FeralMaaka,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::FeralMaaka),
            count: 0,
        }),
        Action::assert(Assertion::PermanentState {
            object: SnapshotRef {
                zone: Zone::Battlefield,
                player: P0,
                name: Some(Card::FeralMaaka),
                index: 0,
            },
            state: vellum_scenario_types::PermanentState {
                colors: vellum_card::Colors(8),
                types: vellum_card::Types(4),
                subtypes: vellum_card::Subtypes([0, 0, 0, 67_108_864, 0, 0, 0, 0, 0]),
                all_creature_types: false,
                keywords: vellum_card::Keywords(4),
                damage: 0,
                attached_to: None,
                enchanted_player: None,
                pt: Some((2, 2)),
            },
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 18,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 18,
        }),
    ])];
}
