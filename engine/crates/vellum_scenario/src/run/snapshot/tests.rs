use vellum_card::effect::build::{create_tokens, you};
use vellum_engine::card::{Ability, CardDef, Face, Types};
use vellum_engine::{CardTable, TurnStep, Zone};

use vellum_scenario::outcome;
use vellum_scenario::prelude::ME;
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};

#[test]
fn stacked_tokens_count_by_multiplicity_in_snapshots_and_assertions() {
    static TOKEN: CardDef = vellum_card::card("Test Token", &[Face::EMPTY.types(Types::ARTIFACT)]);
    static SPELL: CardDef = vellum_card::card(
        "Make Two",
        &[Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&create_tokens(you(), &TOKEN, 2))])],
    )
    .creating(&[&TOKEN]);
    static CARDS: CardTable = CardTable::new(&[&SPELL, &TOKEN]);

    let scenario = Scenario::new("stacked tokens")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &["Make Two"])
        .library(P0, &["Make Two"])
        .library(P1, &["Make Two"])
        .actions(
            const {
                &[
                    ME.casts("Make Two"),
                    Action::Resolve,
                    ME.has(Zone::Battlefield, "Test Token", 2),
                    Action::Assert {
                        assertion: Assertion::Controls {
                            player: P0,
                            card: "Test Token",
                            count: 2,
                        },
                    },
                ]
            },
        );
    let snapshot = outcome(&CARDS, &scenario).expect("scenario with stacked tokens passes");
    assert!(snapshot.iter().any(|a| matches!(
        a,
        Assertion::Controls {
            player: P0,
            card: "Test Token",
            count: 2,
        }
    )));
    assert!(snapshot.iter().any(|a| matches!(
        a,
        Assertion::Tapped {
            player: P0,
            card: "Test Token",
            count: 0,
        }
    )));
}

#[test]
fn a_forced_cast_target_keeps_its_index_among_all_copies() {
    use vellum_card::prelude::{Filter, TargetKind, TargetSpec, return_to_hand, target};
    use vellum_scenario::{Permanent, Slots, trace_with};

    static RELIC: CardDef = vellum_card::card("Test Relic", &[Face::EMPTY.types(Types::ARTIFACT)]);
    static SPELL: CardDef = vellum_card::card(
        "Test Return",
        &[Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::SpellOrPermanent,
                    Filter::Tapped,
                ))
                .effect(&return_to_hand(target()))])],
    );
    static CARDS: CardTable = CardTable::new(&[&SPELL, &RELIC]);
    const RELIC_CARD: Permanent = Permanent::new("Test Relic");
    const CAST: Scenario = Scenario::new("the second copy is the only legal target")
        .hand(P0, &["Test Return"])
        .library(P0, &["Test Relic"])
        .library(P1, &["Test Relic"])
        .permanents(P1, &[RELIC_CARD, RELIC_CARD.tapped()])
        .actions(&[ME.casts("Test Return"), Action::Resolve]);

    for slots in Slots::ALL {
        let trace = trace_with(&CARDS, &CAST, slots).unwrap();
        let chosen = trace[1].forced[0].target_ref.unwrap();
        assert_eq!(chosen.player, P1);
        assert_eq!(chosen.name, Some("Test Relic"));
        assert_eq!(chosen.index, 1);
    }
}
