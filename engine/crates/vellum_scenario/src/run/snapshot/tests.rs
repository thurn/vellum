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
