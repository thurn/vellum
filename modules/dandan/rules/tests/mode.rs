use vellum_module::{
    CardDef, DeckRole, Face, Mode, Mulligan, Seat, SimultaneousDraws, Zone, ZoneRule, card,
};
use vellum_module_dandan_rules::MODES;
use vellum_module_testing::{CardTable, GameTable, Small, TableError, position};

const MODE: Mode = MODES[0];

#[test]
fn dandan_deals_one_shared_library_in_small() {
    let [deck] = MODE.decks else {
        panic!("Dandân offers one deck");
    };
    assert_eq!(deck.key, "forgetful-fish");
    let [library] = deck.lists else {
        panic!("Dandân supplies one library");
    };
    assert_eq!(library.role, DeckRole::SharedLibrary);

    // The cards' rules are tested in the engine. Use their names and quantities
    // here to exercise the kernel's deck and layout checks in isolation.
    let mut definitions: Vec<&'static CardDef> = library
        .cards
        .iter()
        .map(|&(_, name)| {
            let definition: &'static CardDef = Box::leak(Box::new(card(name, &[Face::EMPTY])));
            definition
        })
        .collect();
    definitions.sort_unstable_by_key(|card| card.name);
    let cards = Box::leak(Box::new(CardTable::new(definitions.leak())));

    let format = MODE.format;
    let table = GameTable::new(format, cards, [library.cards, &[]]).unwrap();
    let state = position::<Small>(&table).unwrap();
    assert_eq!(state.players().count(), 2);
    assert_eq!(state.library_cards_from_top(Seat::P0).count(), 80);
    assert_eq!(
        state.library_cards_from_top(Seat::P0).collect::<Vec<_>>(),
        state.library_cards_from_top(Seat::P1).collect::<Vec<_>>(),
    );
    assert_eq!(format.zones(), ZoneRule::SharedLibraryAndGraveyard);
    assert_eq!(state.zone_owners(Zone::Graveyard).count(), 1);
    assert_eq!(
        format.simultaneous_draws(),
        SimultaneousDraws::OneAtATimeFromActivePlayer
    );
    assert_eq!(format.mulligan(), Mulligan::LondonWithFreeRedraw);
    assert!(!format.allows_ante());
    assert!(MODE.prepare.is_none() && MODE.policy.is_none());
    assert!(matches!(
        GameTable::new(format, cards, [library.cards, library.cards]),
        Err(TableError::SecondDeck { count: 80 })
    ));
    assert!(matches!(
        GameTable::for_seats(format, cards, &[library.cards, &[], &[]], &[]),
        Err(TableError::Seats { count: 3 })
    ));
}
