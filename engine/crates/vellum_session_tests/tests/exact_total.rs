//! The prompt of a cost that takes permanents with an exact total mana value (Fabrication
//! Foundry's "Exile one or more other artifacts you control with total mana value X"): the
//! picks are made in any order, one that would miss the total is refused, and Submit waits for
//! exactly the total.

use crate::play;

use play::Play;
use vellum_cards::names::{
    AETHER_SPELLBOMB, FABRICATION_FOUNDRY, ISLAND, LEONIN_SCIMITAR, MIND_STONE, ORNITHOPTER,
    PLAINS, ROD_OF_RUIN, SKY_SKIFF,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};

/// Artifacts with mana value 1, 2, 4 and 0, and cards with mana value 1 and 2 to return.
const BOARD: Scenario = Scenario::new("artifacts of several mana values")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            FABRICATION_FOUNDRY,
            LEONIN_SCIMITAR,
            SKY_SKIFF,
            ROD_OF_RUIN,
            ORNITHOPTER,
            PLAINS,
            PLAINS,
            PLAINS,
        ],
    )
    .graveyard(P0, &[MIND_STONE, AETHER_SPELLBOMB])
    .library(P0, &[ISLAND; 4]);

#[test]
fn an_exact_total_is_picked_in_any_order_and_submitted_only_when_made() {
    let mut play = Play::scenario(&BOARD);
    let find = |play: &Play, name| play.named(name, ZoneName::Battlefield, Side::YOU)[0];
    let [scimitar, skiff, rod, thopter] =
        [LEONIN_SCIMITAR, SKY_SKIFF, ROD_OF_RUIN, ORNITHOPTER].map(|name| find(&play, name));
    play.choose(|c| matches!(c, Candidate::Activate { ability: 1, .. }));
    assert!(play.decision().prompt.is(Purpose::X));
    play.choose(|c| matches!(c, Candidate::Number { n: 3 }));
    let stone = play.named(MIND_STONE, ZoneName::Graveyard, Side::YOU)[0];
    assert!(play.decision().prompt.is(Purpose::Target));
    play.choose(|c| matches!(c, Candidate::Object { slot } if *slot == stone));
    assert!(play.decision().prompt.is(Purpose::ExileCost));
    let opened = play.prompt();
    assert!(
        opened.contains("Exile one or more other artifacts you control with total mana value 3."),
        "{opened}"
    );
    assert!(opened.contains("Submit 0/3"), "{opened}");
    // The Rod alone is more than 3, so a click on it picks nothing.
    play.on(rod);
    assert!(play.prompt().contains("Submit 0/3"), "{}", play.prompt());
    // One with mana value 0 may be picked first, though the engine takes it last.
    let extra = play.on(thopter).unwrap();
    assert!(extra.contains("Submit 0/3"), "{extra}");
    let short = play.on(skiff).unwrap();
    assert!(short.contains("Submit 2/3"), "{short}");
    let made = play.on(scimitar).unwrap();
    assert!(made.contains("Submit 3/3"), "{made}");
    assert_eq!(play.press(ButtonId::Confirm), None);
    for name in [LEONIN_SCIMITAR, SKY_SKIFF, ORNITHOPTER] {
        assert_eq!(
            play.named(name, ZoneName::Exile, Side::YOU).len(),
            1,
            "{name}"
        );
    }
    assert_eq!(
        play.named(ROD_OF_RUIN, ZoneName::Battlefield, Side::YOU)
            .len(),
        1
    );
}
