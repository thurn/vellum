use vellum_card::effect::build::{create_tokens, you};
use vellum_card::prelude::{Filter, TargetKind, TargetSpec, return_to_hand, target};
use vellum_engine::card::{Ability, CardDef, Face, Types};
use vellum_engine::{CardTable, TurnStep, Zone};

use vellum_scenario::outcome;
use vellum_scenario::prelude::ME;
use vellum_scenario::{
    Action, Assertion, P0, P1, Permanent, Scenario, Slots, trace_with, watch_with,
};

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

static RELIC: CardDef = vellum_card::card("Test Relic", &[Face::EMPTY.types(Types::ARTIFACT)]);
const RETURN: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::INSTANT);
const RELIC_CARD: Permanent = Permanent::new("Test Relic");
const COPIES: Scenario = Scenario::new("two copies of the same permanent")
    .hand(P0, &["Test Return"])
    .library(P0, &["Test Relic"])
    .library(P1, &["Test Relic"])
    .permanents(P1, &[RELIC_CARD, RELIC_CARD.tapped()]);

const RETURN_TARGET: Ability = Ability::spell().effect(&return_to_hand(target()));

#[test]
fn a_forced_cast_target_keeps_its_index_among_all_copies() {
    static MIXED: CardDef = vellum_card::card(
        "Test Return",
        &[RETURN.abilities(&[RETURN_TARGET.target(&TargetSpec::one(
            TargetKind::SpellOrPermanent,
            Filter::Tapped,
        ))])],
    );
    static ORDINARY: CardDef = vellum_card::card(
        "Test Return",
        &[RETURN.abilities(&[RETURN_TARGET.target(&TargetSpec::permanent(Filter::Tapped))])],
    );
    static MIXED_CARDS: CardTable = CardTable::new(&[&MIXED, &RELIC]);
    static ORDINARY_CARDS: CardTable = CardTable::new(&[&ORDINARY, &RELIC]);
    const CAST: Scenario = COPIES.actions(&[ME.casts("Test Return"), Action::Resolve]);

    for cards in [&MIXED_CARDS, &ORDINARY_CARDS] {
        for slots in Slots::ALL {
            let trace = trace_with(cards, &CAST, slots).unwrap();
            let chosen = trace[1].forced[0].target_ref.unwrap();
            assert_eq!(chosen.player, P1);
            assert_eq!(chosen.name, Some("Test Relic"));
            assert_eq!(chosen.index, 1);
        }
    }
}

#[test]
fn a_permanent_or_player_target_identifies_the_chosen_copy() {
    static SPELL: CardDef = vellum_card::card(
        "Test Return",
        &[RETURN.abilities(&[
            RETURN_TARGET.target(&TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Any))
        ])],
    );
    static CARDS: CardTable = CardTable::new(&[&SPELL, &RELIC]);
    const CAST: Scenario = COPIES.actions(&[
        ME.casts("Test Return"),
        ME.targets("Test Relic"),
        Action::Resolve,
    ]);

    let dealt = trace_with(&CARDS, &CAST, Slots::Dealt).unwrap();
    for slots in Slots::ALL {
        let trace = trace_with(&CARDS, &CAST, slots).unwrap();
        assert_eq!(trace, dealt, "trace differed under {slots:?} slots");
        let chosen = trace[1].target_ref.unwrap();
        assert_eq!(chosen.player, P1);
        assert_eq!(chosen.name, Some("Test Relic"));
        assert_eq!(chosen.index, 0);

        // Only the second copy started tapped, so bouncing the first copy in
        // battlefield order leaves the tapped copy behind under every slot order.
        let mut survivor = None;
        watch_with(&CARDS, &CAST, slots, |state, _| {
            if let [slot] = state.battlefield() {
                survivor = Some(state.object(*slot).is_tapped());
            }
        })
        .unwrap();
        assert_eq!(survivor, Some(true));
    }
}

#[test]
fn activation_names_the_untapped_copy_by_its_setup_position() {
    use vellum_card::prelude::{Cost, CostPart, gain_life};
    use vellum_scenario::{Permanent, SetupSource, Slots, trace_with};

    static RELIC: CardDef = vellum_card::card(
        "Test Relic",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[
                Ability::activated(Cost::of_parts(&[CostPart::TAP])).effect(&gain_life(you(), 1))
            ])],
    );
    static CARDS: CardTable = CardTable::new(&[&RELIC]);
    const COPY: Permanent = Permanent::new("Test Relic");
    const ACTIVATE: Scenario = Scenario::new("only the second copy can tap")
        .permanents(P0, &[COPY.tapped(), COPY])
        .library(P0, &["Test Relic"])
        .library(P1, &["Test Relic"])
        .actions(&[ME.activates("Test Relic", 0), Action::Resolve]);

    for slots in Slots::ALL {
        let trace = trace_with(&CARDS, &ACTIVATE, slots).unwrap();
        assert_eq!(
            trace[0].source_ref,
            Some(SetupSource {
                player: P0,
                index: 1
            })
        );
    }
}
