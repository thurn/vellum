//! How the dump for the oracles writes cards with marked colors (CR 207.5).

use vellum_card::{Ability, CardDef, Face, Types};
use vellum_engine::CardTable;
use vellum_scenario::prelude::ME;
use vellum_scenario::{P0, Scenario, to_json};

static MARKED: CardDef = vellum_card::card(
    "Test Marked Land",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::deck_colors(2)],
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&MARKED]);

#[test]
fn each_marked_copy_says_its_place_among_its_namesakes() {
    const SCENARIO: Scenario = Scenario::new("marked")
        .hand(
            P0,
            &[
                "Test Marked Land",
                "Test Marked Land [WU]",
                "Test Marked Land [BR]",
            ],
        )
        .library(P0, &["Test Marked Land"])
        .actions(&[ME.life(20)]);
    let json: serde_json::Value =
        serde_json::from_str(&to_json(&CARDS, &[(MARKED.name, &[SCENARIO])])).unwrap();
    let player = &json[0]["setup"]["players"][0];
    assert_eq!(player["hand"], serde_json::json!(vec![MARKED.name; 3]));
    let marked = |place: u8, colors: [&str; 2]| {
        serde_json::json!({
            "zone": "hand", "card": MARKED.name, "place": place, "colors": colors,
        })
    };
    assert_eq!(
        player["deck_colors"],
        serde_json::json!([marked(1, ["white", "blue"]), marked(2, ["black", "red"])])
    );
}
