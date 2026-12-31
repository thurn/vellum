use vellum_card::definition::Shape;
use vellum_card::{CardDef, Face, Supertypes, Types};
use vellum_kernel::Seat;
use vellum_kernel::format::Format;
use vellum_kernel::state::TurnStep;
use vellum_module_testing::{
    CardTable, Decklist, GameTable, Large, Layout, Misfit, Small, position,
};

static NO_CARDS: CardTable = CardTable::new(&[]);
static TEST_CARD: CardDef = CardDef {
    name: "Fixture Captain",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        supertypes: Supertypes::LEGENDARY,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
static CARDS: CardTable = CardTable::new(&[&TEST_CARD]);

fn assert_position<L: Layout>(format: Format) {
    let table = GameTable::new(format, &NO_CARDS, [&[], &[]]).unwrap();
    let state = position::<L>(&table).unwrap();
    assert_eq!(state.turn().number(), 1);
    assert_eq!(state.turn().active(), Seat::P0);
    assert_eq!(state.turn().step(), TurnStep::PrecombatMain);
    assert_eq!(state.turn().priority(), Seat::P0);
    assert_eq!(state.players().count(), 2);
    assert_eq!(
        state.player(Seat::P0).life(),
        L::Life::from(format.starting_life(Seat::P0))
    );
}

#[test]
fn module_position_fixture_uses_the_tables_format_in_both_layouts() {
    for format in [Format::CONSTRUCTED, Format::shared_deck()] {
        assert_position::<Small>(format);
        assert_position::<Large>(format);
    }
}

#[test]
fn module_position_fixture_propagates_a_layout_misfit() {
    let empty: &Decklist = &[];
    let commander: &Decklist = &[(1, TEST_CARD.name)];
    let table = GameTable::with_commanders(
        Format::commander(),
        &CARDS,
        &[empty; 3],
        &[commander; 3],
        &[],
    )
    .unwrap();
    assert!(matches!(position::<Small>(&table), Err(Misfit::Commanders)));
    assert_eq!(position::<Large>(&table).unwrap().players().count(), 3);
}
