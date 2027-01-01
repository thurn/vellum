//! What the prompts of an effect that looks at, searches or untaps cards say.

use super::scenarios::{
    ICEBERG_BOTTOM, ICEBERG_MANA_SOURCES, ICEBERG_SCRY, PICTURES_TAKES_TWO, THUNDERTRAP_TRAINER,
    TRINKET_KNOWN_TOP, WINDS_OVERLOAD, WINDS_SINGLE,
};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, THEM, TurnStep};

use super::{Msg, Purpose, Scenario, asked_in, asks, decisions, english, library, line, names};
use crate::common::fixtures::{
    MAP_EXPLORES_NONLAND, SPELLBINDER, TRINKET_MAGE_FINDS_PORTABLE_HOLE,
};

#[test]
fn aangs_iceberg_waterbends_its_cost_then_scries_two() {
    assert_eq!(
        asks(
            &[ICEBERG_BOTTOM, ICEBERG_SCRY, ICEBERG_MANA_SOURCES],
            &[Purpose::Waterbend, Purpose::Scry]
        ),
        [
            "manaPayment pay waterbend pick: \"Pay {3}.\" 0/0 {3} \
             you's battlefield",
            // A card for the bottom, of the two and then of the one left; then the top's order.
            "chooseUpTo split scry first: \"Scry\" 2/2 >bottom >top you's library",
            "chooseUpTo split scry first: \"Scry\" 2/1 >bottom >top you's library",
            "chooseObject split scry second: \"Scry\" 2/0 >bottom >top you's library",
            // The mana-source scenario can continue after its first bender.
            "manaPayment pay waterbend pick: \"Pay {2}.\" 0/0 {2} \
             you's battlefield",
        ]
    );
}

#[test]
fn thundertrap_trainer_looks_at_the_top_four_for_a_card_to_take() {
    assert_eq!(
        asks(&[THUNDERTRAP_TRAINER], &[Purpose::Look]),
        [
            // A private look is headed "Choose One" over "Reveal a noncreature, nonland
            // card?"; the pick after a yes names what the card's filter takes.
            "yesNo pick look whether: \"Choose One\" 4/1 >hand you's library about 2",
            "chooseObject pick look pick: \"Put a noncreature, nonland card into your hand.\" 4/1 \
             >hand you's library about 2",
        ]
    );
    let look = decisions(&[THUNDERTRAP_TRAINER])
        .into_iter()
        .find(|d| d.prompt.is(Purpose::Look))
        .unwrap();
    assert_eq!(look.prompt.words.confirm, Msg::prompt_submit());
    assert_eq!(
        crate::common::english(&look.prompt.words.decline),
        "Decline"
    );
}

/// The heading counts the cards the look may take, so that a player who may take two is not
/// told to choose one.
#[test]
fn a_look_that_may_take_two_revealed_cards_is_headed_with_that_number() {
    let looks: Vec<_> = decisions(&[PICTURES_TAKES_TWO])
        .into_iter()
        .filter(|d| d.prompt.is(Purpose::Look))
        .collect();
    assert!(!looks.is_empty());
    for look in looks {
        assert_eq!(english(&look.prompt.title), "Choose Up To Two");
        assert_eq!(english(&look.prompt.subtitle), "Reveal creature cards?");
    }
}

#[test]
fn elite_spellbinder_looks_at_the_opponents_hand_for_a_card_to_exile() {
    let asked = asks(&[*SPELLBINDER], &[Purpose::Look]);
    assert!(!asked.is_empty());
    for look in &asked {
        // A hand is looked at whole: the prompt counts no cards. Arena's words name the
        // card's filter, "Exile a nonland card?" (`qF4GF-vfc8Y 30:13.0`).
        let rest = look
            .strip_prefix("yesNo pick look whether: \"Exile a nonland card?\"")
            .or_else(|| look.strip_prefix("chooseObject pick look pick: \"Exile a nonland card.\""))
            .unwrap_or_else(|| panic!("{look}"));
        let about = rest
            .strip_prefix(" 0/1 >exile opponent's hand about ")
            .unwrap_or_else(|| panic!("{look}"));
        assert!(about.parse::<usize>().is_ok_and(|n| n > 0), "{look}");
    }
    let look = decisions(&[*SPELLBINDER])
        .into_iter()
        .find(|d| d.prompt.is(Purpose::Look))
        .unwrap();
    assert_eq!(look.prompt.words.confirm, Msg::prompt_submit());
    assert_eq!(
        crate::common::english(&look.prompt.words.decline),
        "Decline"
    );
}

/// A fateseal of two cards is a scry's split of the opponent's library, whose words name the
/// library as theirs.
#[test]
fn a_fateseal_of_two_deals_out_the_opponents_cards() {
    let d = decisions(&library::actions::fateseal::TWO_CARDS[..1])
        .into_iter()
        .find(|d| d.prompt.is(Purpose::Scry))
        .unwrap();
    assert_eq!(d.prompt.title, Msg::prompt_fateseal_many_title());
    assert_eq!(
        crate::common::english(&d.prompt.subtitle),
        "Drag cards to put them on the top or bottom of their library."
    );
}

#[test]
fn jace_fateseals_and_puts_two_cards_back() {
    let scenarios: Vec<_> = library::actions::fateseal::SCENARIOS
        .iter()
        .chain(library::actions::fateseal::TOP_OR_BOTTOM)
        .chain(library::library::PUT_BACK_IN_ORDER)
        .chain(library::library::PUT_BACK)
        .copied()
        .collect();
    assert_eq!(
        asks(&scenarios, &[Purpose::Fateseal, Purpose::PutBack]),
        [
            "yesNo yesNo fateseal pick: \"Top of Library\" 1/0 >bottom >top \
             opponent's library about 1",
            "yesNo yesNo fateseal pick: \"Top of Library\" 1/0 >bottom >top \
             you's library about 1",
            "chooseObject split put-back first: \"Put two cards on top.\" 0/2 >onTop you's hand",
            "chooseObject split put-back first: \"Put a card on top.\" 0/1 >onTop you's hand",
        ]
    );
}

#[test]
fn a_maps_explore_asks_whether_the_revealed_card_goes_to_the_graveyard() {
    assert_eq!(
        asks(&[*MAP_EXPLORES_NONLAND], &[Purpose::Explore]),
        ["yesNo yesNo explore pick: \"Explore\" 1/0 >graveyard >top you's library about 1"]
    );
    let explore = decisions(&[*MAP_EXPLORES_NONLAND])
        .into_iter()
        .find(|d| d.prompt.is(Purpose::Explore))
        .unwrap();
    assert_eq!(
        crate::common::english(&explore.prompt.words.yes),
        "Graveyard"
    );
    assert_eq!(crate::common::english(&explore.prompt.words.no), "Library");
}

#[test]
fn time_spiral_untaps_up_to_six_lands() {
    use vellum_engine::DecisionKind;
    use vellum_scenario::{Action, P0, P1, Pick};

    const SCENARIO: Scenario = Scenario::new("Time Spiral offers to untap lands after the shuffle")
        .battlefield(P0, &[names::ISLAND; 6])
        .hand(P0, &[names::TIME_SPIRAL])
        .library(P0, &[names::ISLAND; 7])
        .library(P1, &[names::PLAINS; 7])
        .actions(&[
            Action::cast(P0, names::TIME_SPIRAL),
            Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
        ]);
    let (decision, record, _) = asked_in(&[SCENARIO])
        .into_iter()
        .find(|(decision, _, _)| decision.prompt.is(Purpose::Untap))
        .expect("Time Spiral offers to untap lands");
    assert_eq!(
        line(&decision, &record),
        "chooseUpTo pick untap pick: \"Untap up to six lands.\" 0/6 you's battlefield"
    );
}

#[test]
fn ponder_asks_whether_to_shuffle() {
    use vellum_scenario::prelude::{ME, P0, P1, Resolve};

    const SCENARIO: Scenario = Scenario::new("Ponder offers to shuffle")
        .hand(P0, &[names::PONDER])
        .battlefield(P0, &[names::ISLAND])
        .library(P0, &[names::PLAINS, names::SWAMP, names::FOREST])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(names::PONDER),
            Resolve,
            ME.picks(names::FOREST),
            ME.picks(names::SWAMP),
            ME.no(),
        ]);
    let decision = decisions(&[SCENARIO])
        .into_iter()
        .find(|decision| decision.prompt.is(Purpose::MayShuffle))
        .expect("Ponder offers to shuffle");
    assert_eq!(crate::common::english(&decision.prompt.title), "Shuffle?");
    assert_eq!(
        crate::common::english(&decision.prompt.words.yes),
        "Take Action"
    );
    assert_eq!(crate::common::english(&decision.prompt.words.no), "Decline");
}

#[test]
fn trinket_mage_may_search_for_up_to_one_card() {
    assert_eq!(
        asks(
            &[*TRINKET_MAGE_FINDS_PORTABLE_HOLE, TRINKET_KNOWN_TOP],
            &[Purpose::MaySearch, Purpose::Search, Purpose::Fateseal]
        ),
        [
            "yesNo yesNo may-search pick: \"Search your library for an artifact card with mana \
             value 1 or less?\" 0/0",
            "chooseUpTo pick search pick: \"Choose Up To One\" 0/1 you's library",
            // The known-top search scenario first uses Jace to look at that card.
            "yesNo yesNo fateseal pick: \"Top of Library\" 1/0 >bottom >top \
             you's library about 1",
        ]
    );
}

#[test]
fn winds_of_abandon_searches_for_a_land_per_creature_exiled() {
    assert_eq!(
        asks(&[WINDS_SINGLE, WINDS_OVERLOAD], &[Purpose::Search]),
        [
            // Each creature's controller searches their own library.
            "chooseUpTo pick search pick: \"Choose Up To One\" 0/1 you's library",
            "chooseUpTo pick search pick: \"Search for up to two basic land cards.\" 0/2 you's library",
        ]
    );
}

#[test]
fn mana_tithe_asks_its_target_to_pay_one() {
    assert_eq!(
        asks(
            library::actions::counter::UNLESS_PAID,
            &[Purpose::UnlessPays]
        ),
        ["yesNo yesNo unless-pays pick: \"Pay {1}.\" 0/0 {1}"]
    );
    let pays = decisions(library::actions::counter::UNLESS_PAID)
        .into_iter()
        .find(|d| d.prompt.is(Purpose::UnlessPays))
        .unwrap();
    assert_eq!(crate::common::english(&pays.prompt.words.yes), "Auto Pay");
    assert_eq!(crate::common::english(&pays.prompt.words.no), "Decline");
}

/// Two abilities of one creature, which Whirlwind Denial asks about one at a time.
const DENIED_TWICE: Scenario = Scenario::new("Whirlwind Denial meets two abilities of one Dragon")
    .interaction(&[names::WHIRLWIND_DENIAL, names::SHIVAN_DRAGON])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::ISLAND; 3])
    .hand(P0, &[names::WHIRLWIND_DENIAL])
    .battlefield(
        P1,
        &[
            names::SHIVAN_DRAGON,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .actions(&[
        THEM.activates(names::SHIVAN_DRAGON, 0),
        THEM.activates(names::SHIVAN_DRAGON, 0),
        THEM.passes(),
        ME.casts(names::WHIRLWIND_DENIAL),
        Resolve,
        THEM.yes(),
        THEM.no(),
    ]);

/// Both questions named the Dragon, so the player could not tell which ability a payment saved.
#[test]
fn whirlwind_denial_says_which_ability_of_a_creature_it_asks_about() {
    let asked: Vec<_> = decisions(&[DENIED_TWICE])
        .into_iter()
        .filter(|d| d.prompt.is(Purpose::UnlessPays))
        .map(|d| (d.prompt.about_ability, english(&d.prompt.words.yes)))
        .collect();
    // The topmost first.
    assert_eq!(
        asked,
        [(Some(1), "Auto Pay".into()), (Some(0), "Auto Pay".into())]
    );
}
