//! What both players read on creatures that exchanged their text boxes.

use vellum_cards::names;
use vellum_engine::TurnStep;
use vellum_scenario::Action::Resolve;
use vellum_scenario::prelude::{ME, THEM, advance_to};
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::protocol::{PlayerView, StackItem};

const WORDS: &str = names::EXCHANGE_OF_WORDS;
const TIM: &str = names::PRODIGAL_SORCERER;
const BEAR: &str = names::GRIZZLY_BEARS;
const BOUNCE: &str = names::SINK_INTO_STUPOR;

const DEALS: &str = "{T}: This creature deals 1 damage to any target.";

/// Player 0 exchanges the text of their Grizzly Bears and player 1's Prodigal Sorcerer, and uses the
/// ability. Player 1 then returns the enchantment to its owner's hand.
const EXCHANGE: &Scenario = &Scenario::new("exchanged text boxes in view")
    .battlefield(P0, &[BEAR, names::ISLAND, names::ISLAND, names::ISLAND])
    .hand(P0, &[WORDS])
    .battlefield(P1, &[TIM, names::ISLAND, names::ISLAND, names::ISLAND])
    .hand(P1, &[BOUNCE])
    .library(P0, &[names::ISLAND; 4])
    .library(P1, &[names::ISLAND; 4])
    .actions(&[
        ME.casts(WORDS),
        Resolve,
        ME.targets(BEAR),
        Resolve,
        ME.activates_merged(BEAR, 0, 0),
        ME.targets_player(THEM),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(BOUNCE),
        THEM.targets(WORDS),
        Resolve,
    ]);

/// The rules text that differs from the printed text of the permanent named `name`.
fn text<'a>(view: &'a PlayerView, name: &str) -> Option<&'a str> {
    (view.objects.iter())
        .find(|object| object.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("no {name} in view"))
        .text
        .as_deref()
}

#[test]
fn both_players_read_the_exchanged_text_until_it_goes_back() {
    let views = crate::common::views(EXCHANGE, |_, _, _| {});
    let exchanged = (views.iter())
        .filter(|pair| text(&pair[0], TIM) == Some(""))
        .count();
    assert!(
        exchanged > 0,
        "the Sorcerer's text box is empty at some point"
    );
    for pair in &views {
        let same = text(&pair[0], BEAR) == text(&pair[1], BEAR);
        assert!(
            same && text(&pair[0], TIM) == text(&pair[1], TIM),
            "both seats read the same"
        );
        for view in pair {
            if let Some(shown) = text(view, BEAR) {
                assert_eq!(shown, DEALS);
            }
            for item in &view.stack {
                if let StackItem::Ability { name, text, .. } = item
                    && name == BEAR
                {
                    assert_eq!(text.as_deref(), Some(DEALS));
                }
            }
        }
    }
    let last = views.last().expect("the scenario has positions");
    assert_eq!((text(&last[0], BEAR), text(&last[0], TIM)), (None, None));
}

/// A legendary creature's text names it, and the creature that has the text now is the one meant.
const LEGEND: &Scenario = &Scenario::new("a legend's exchanged text in view")
    .battlefield(P0, &[BEAR, names::ISLAND, names::ISLAND, names::ISLAND])
    .hand(P0, &[WORDS])
    .battlefield(P1, &[names::JESKA_WARRIOR_ADEPT])
    .actions(&[ME.casts(WORDS), Resolve, ME.targets(BEAR), Resolve]);

#[test]
fn exchanged_text_names_the_creature_that_has_it() {
    let views = crate::common::views(LEGEND, |_, _, _| {});
    for view in views.last().expect("the scenario has positions") {
        let shown = text(view, BEAR).expect("the Bears show the text they took");
        assert!(shown.contains("Grizzly Bears deals 1 damage"), "{shown}");
        assert!(!shown.contains("Jeska"), "{shown}");
    }
}
