//! The power of a card that counts cards or permanents, where the card is not a permanent. A characteristic-defining ability works in every zone ([CR 604.3]):
//! "Characteristic-defining abilities function in all zones."
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_engine::{GameTable, State, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::prelude::{ME, Resolve};

use crate::{CARDS, names};

/// The power and toughness of the Psychosis Crawler in `zone`.
fn crawler(table: &GameTable, state: &State, zone: Zone) -> (i64, i64) {
    let slot = (state.in_zone(zone))
        .filter(|slot| state.definition_name(table, slot) == names::PSYCHOSIS_CRAWLER)
        .sole()
        .expect("the zone holds the card");
    let pt = (state.power(table, slot), state.toughness(table, slot));
    (pt.0.into(), pt.1.into())
}

#[test]
fn a_power_that_counts_a_hand_is_read_off_the_battlefield() {
    const CRAWLER: &str = names::PSYCHOSIS_CRAWLER;
    const HAND: &[&str] = &[names::ISLAND, names::ISLAND, names::ISLAND];
    const OPPONENT: Scenario = Scenario::new("a hand counted").hand(P1, &[names::FOREST]);
    // In its owner's hand the card counts itself.
    const IN_HAND: Scenario =
        OPPONENT.hand(P0, &[CRAWLER, names::ISLAND, names::ISLAND, names::ISLAND]);
    const CAST: Scenario = IN_HAND
        .battlefield(P0, &[names::ISLAND; 5])
        .actions(&[ME.casts(CRAWLER)]);
    for (scenario, zone, expected) in [
        (IN_HAND, Zone::Hand, 4),
        (
            OPPONENT.hand(P0, HAND).graveyard(P0, &[CRAWLER]),
            Zone::Graveyard,
            3,
        ),
    ] {
        let (table, state) = vellum_scenario::position(&CARDS, &scenario).unwrap();
        assert_eq!(
            crawler(&table, &state, zone),
            (expected, expected),
            "{zone:?}"
        );
    }

    let (table, _) = vellum_scenario::position(&CARDS, &CAST).unwrap();
    let mut last = None;
    vellum_scenario::watch(&CARDS, &CAST, |state, _| last = Some(*state))
        .unwrap_or_else(|error| panic!("{error}"));
    let state = last.unwrap();
    // On the stack it has left the hand it counts.
    assert_eq!(crawler(&table, &state, Zone::Stack), (3, 3));
}

/// Dauthi Warlord off the battlefield counts the permanents that have shadow, printed or given
/// by layer 6.
#[test]
fn a_power_that_counts_a_keyword_is_read_off_the_battlefield() {
    const BOARD: Scenario = Scenario::new("shadow counted")
        .hand(P0, &[names::DAUTHI_WARLORD])
        .battlefield(P0, &[names::SOLTARI_EMISSARY, names::PLAINS])
        .battlefield(P1, &[names::DAUTHI_SLAYER]);
    const GAINED: Scenario = BOARD.actions(&[ME.activates(names::SOLTARI_EMISSARY, 0), Resolve]);
    let power = |table: &GameTable, state: &State| {
        let slot = (state.in_zone(Zone::Hand))
            .into_iter()
            .find(|&slot| state.definition_name(table, slot) == names::DAUTHI_WARLORD)
            .expect("the hand holds the card");
        i64::from(state.power(table, slot))
    };

    let (table, state) = vellum_scenario::position(&CARDS, &BOARD).unwrap();
    assert_eq!(power(&table, &state), 1);

    let (table, _) = vellum_scenario::position(&CARDS, &GAINED).unwrap();
    let mut last = None;
    vellum_scenario::watch(&CARDS, &GAINED, |state, _| last = Some(*state))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(power(&table, &last.unwrap()), 2);
}
