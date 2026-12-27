//! A permanent that enters and is attached by its own ability, with no decision in between.

use vellum_cards::CARDS;
use vellum_cards::names::{ISLAND, MOUNTAIN, RAGEFORM};
use vellum_cards::props::Prop;
use vellum_engine::Seat;
use vellum_scenario::prelude::{P0, P1, Scenario};

use super::affected::prepared;

/// Rageform enters, its ability manifests a card, and then Rageform moves onto that card. The
/// other player has nothing to answer meanwhile, so one view covers all three, and Rageform is
/// attached at its end. The script must not show it attached before the card arrives.
#[test]
fn a_permanent_moves_onto_its_host_after_the_host_arrives() {
    const FORM: Scenario = Scenario::new("Rageform enchants the card it manifested")
        .hand(P0, &[RAGEFORM])
        .battlefield(P0, &[MOUNTAIN; 4])
        .library(P0, &[Prop::Vanilla, ISLAND])
        .library(P1, &[ISLAND, ISLAND]);
    let mut game = prepared(&CARDS, &FORM, Seat::P1);
    let mut views = Vec::new();
    while let Some(view) = game.next_view() {
        views.push(view.script.expect("a view's script").to_string());
    }
    let steps = views
        .iter()
        .find(|steps| steps.contains("(Rageform) stack>battlefield"))
        .unwrap_or_else(|| panic!("Rageform never enters: {views:?}"));
    let line = |part: &str| {
        (steps.lines())
            .position(|line| line.contains("fly ") && line.contains(part))
            .unwrap_or_else(|| panic!("no {part}:\n{steps}"))
    };
    let arrives = line("library>battlefield");
    let attaches = line("(Rageform) battlefield>battlefield on");
    assert!(arrives < attaches, "{steps}");
}
