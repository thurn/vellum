//! The catalog of Attraction printings, read from `data/supplements.json`.

use vellum_card::{AttractionPrint, Supplement};
use vellum_cards::{CARDS, names};
use vellum_engine::{Format, GameTable, TableError, Zone};
use vellum_scenario::{P0, Scenario, run};
use vellum_scenario_types::{Action, Assertion, Player, Resolve};

/// Every printing has a name, a place in its set and at least two lights, 6 among them and never 1.
#[test]
fn every_printing_is_lit_on_six_and_dark_on_one() {
    assert_eq!(CARDS.attractions().len(), 87);
    for card in CARDS.attractions() {
        assert!(!card.name.is_empty() && card.set == "unf", "{card:?}");
        assert!(card.lights.has(6) && !card.lights.has(1), "{card:?}");
    }
}

/// The library's scenarios name these two printings by number.
#[test]
fn information_booth_has_its_own_lights_in_each_printing() {
    let printed = |number: u16| CARDS.attraction(AttractionPrint(number)).unwrap();
    for (number, collector, lit) in [(49, "218a", 2), (50, "218b", 3)] {
        let card = printed(number);
        assert_eq!(
            (card.name, card.number),
            (names::INFORMATION_BOOTH, collector)
        );
        let lights: Vec<u8> = (1..=6).filter(|&n| card.lights.has(n)).collect();
        assert_eq!(lights, [lit, 6]);
    }
}

#[test]
fn a_printing_the_catalog_lacks_is_refused() {
    let unknown = AttractionPrint(u16::MAX);
    let brings = [Supplement {
        attractions: &[unknown],
        sheets: &[],
    }];
    let decks: [&[(u8, &str)]; 2] = [&[], &[]];
    let table = GameTable::with_supplements(
        Format::constructed(),
        &CARDS,
        &decks,
        &[],
        &[],
        &[],
        &brings,
    );
    assert_eq!(table.err(), Some(TableError::UnknownAttraction(unknown)));
}

const fn released(battlefield: &'static [&'static str], actions: &'static [Action]) -> Scenario {
    Scenario::new("Release to the Wind exiles a permanent its owner may cast for free")
        .battlefield(P0, battlefield)
        .hand(P0, &[names::RELEASE_TO_THE_WIND])
        .actions(actions)
}

const fn exiled(card: &'static str, castable: bool) -> [Action; 4] {
    [
        Player(P0).casts(names::RELEASE_TO_THE_WIND),
        Resolve,
        Player(P0).has(Zone::Exile, card, 1),
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Exile,
            card,
            available: castable,
        }),
    ]
}

/// "If a card with an Astrotorium card back would be put into a zone other than the battlefield,
/// exile, or the command zone from anywhere, instead its owner puts it into the command zone."
/// (CR 718.6). Such a card never reaches the stack, so it can't be cast, though another artifact
/// can. Forge offers the cast. `XMage` has no Attractions, so no oracle settles it.
#[test]
fn an_exiled_attraction_cannot_be_cast_though_another_artifact_can() {
    const LANDS: &str = names::ISLAND;
    const BOOTH: Scenario = released(
        &[LANDS, LANDS, LANDS, names::INFORMATION_BOOTH],
        &exiled(names::INFORMATION_BOOTH, false),
    );
    const THOPTER: Scenario = released(
        &[LANDS, LANDS, LANDS, names::ORNITHOPTER],
        &exiled(names::ORNITHOPTER, true),
    );
    for scenario in [BOOTH, THOPTER] {
        if let Err(failure) = run(&CARDS, &scenario) {
            panic!("{failure:?}");
        }
    }
}
