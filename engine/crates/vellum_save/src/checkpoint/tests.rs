use vellum_engine::state::CounterKind;

use super::CounterName;

/// A save names a kind of counter as the rules do, and every kind of the list is read
/// back from its name.
#[test]
fn every_kind_of_counter_round_trips_through_its_name_in_a_save() {
    for &kind in CounterKind::ALL {
        let saved = serde_json::to_string(&CounterName(kind)).unwrap();
        assert_eq!(saved, format!("{:?}", kind.name()));
        let read: CounterName = serde_json::from_str(&saved).unwrap();
        assert_eq!(read, CounterName(kind));
    }
    assert!(serde_json::from_str::<CounterName>("\"no such\"").is_err());
}

/// The names saves were written with, which no change to the list may move.
#[test]
fn the_saved_names_of_the_kinds_stay() {
    let names: Vec<&str> = CounterKind::ALL.iter().map(|k| k.name()).collect();
    assert!(
        ["+1/+1", "-1/-1", "loyalty", "time", "story", "chorus"]
            .iter()
            .all(|name| names.contains(name))
    );
}

/// A game of two players whose deck is an artifact that adds an energy counter.
fn counter_game() -> (vellum_engine::GameTable, vellum_engine::State) {
    use vellum_card::definition::Shape;
    use vellum_engine::card::{Ability, Amount, CardDef, Cost, Effect, Face, Players, Types};
    use vellum_engine::{CardTable, Decklist, Format, GameTable, Profile, State};

    static SOURCE: CardDef = CardDef {
        name: "Test Energy Source",
        shape: Shape::Single,
        faces: &[Face {
            types: Types::ARTIFACT,
            abilities: &[
                Ability::activated(Cost::TAP).effect(&Effect::AddPlayerCounters {
                    player: Players::You,
                    kind: CounterKind::Energy,
                    count: Amount::Fixed(1),
                }),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static CARDS: CardTable = CardTable::new(&[&SOURCE]);
    const DECK: &Decklist = &[(40, "Test Energy Source")];

    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let state = State::deal(&table, 5, Profile::EXACT).unwrap();
    (table, state)
}

#[test]
fn a_checkpoint_restores_player_counters_from_the_save() {
    use super::Checkpoint;
    use vellum_engine::Seat;

    let (table, mut start) = counter_game();
    start.board().begin_before_turn(2, Seat::P1);
    start
        .add_player_counters(Seat::P0, CounterKind::Energy, 7)
        .unwrap();
    start
        .add_player_counters(Seat::P1, CounterKind::Energy, 11)
        .unwrap();
    let file = serde_json::to_vec(&Checkpoint::of(&table, &start)).unwrap();
    let loaded: Checkpoint = serde_json::from_slice(&file).unwrap();
    let (_, mut restored) = counter_game();
    loaded.arrange(&table, &mut restored, 5).unwrap();
    assert_eq!(
        restored.player_counters_of(Seat::P0, CounterKind::Energy),
        7
    );
    assert_eq!(
        restored.player_counters_of(Seat::P1, CounterKind::Energy),
        11
    );
}

/// Either of two tokens created for one exiled card returns it as it leaves, so a save keeps both
/// links. So it does with the links to a token and its copy that share the abilities of the card. It
/// keeps the creature the card is encoded on too.
#[test]
fn a_checkpoint_keeps_every_permanent_an_exiled_card_is_linked_to() {
    use super::{Checkpoint, LinkKind, Memo};
    use vellum_engine::Seat;
    use vellum_engine::state::Zone;

    let (table, mut start) = counter_game();
    start.board().begin_before_turn(2, Seat::P1);
    let cards: Vec<_> = start.library(Seat::P0)[..3].to_vec();
    for &slot in &cards[..2] {
        start.board().place(slot, Zone::Battlefield).unwrap();
    }
    start.board().place(cards[2], Zone::Exile).unwrap();
    for &slot in &cards[..2] {
        let link = Memo::linked(LinkKind::ExiledFor, start.object_ref(slot));
        start.board().remember(cards[2], link).unwrap();
        let shared = Memo::linked(LinkKind::ExiledWith, start.object_ref(slot));
        start.board().remember(cards[2], shared).unwrap();
    }
    let encoded = Memo::linked(LinkKind::EncodedOn, start.object_ref(cards[0]));
    start.board().remember(cards[2], encoded).unwrap();
    let haunts = Memo::linked(LinkKind::Haunts, start.object_ref(cards[1]));
    start.board().remember(cards[2], haunts).unwrap();
    let by = start.definition(cards[0]).record(&table).0;
    let by_ability = Memo::ExiledByAbilityOf(by);
    start.board().remember(cards[2], by_ability).unwrap();
    let before_the_game = Memo::ExiledBeforeShuffle(by);
    start.board().remember(cards[2], before_the_game).unwrap();
    let saved = Checkpoint::of(&table, &start);
    let (_, mut restored) = counter_game();
    saved.arrange(&table, &mut restored, 5).unwrap();
    let exiled = restored.in_zone(Zone::Exile).sorted(|slot| slot);
    assert_eq!(restored.exiled_before_shuffle(exiled[0]), Some(by));
    assert_eq!(restored.memos(exiled[0]).exiled_for().count(), 2);
    assert_eq!(restored.memos(exiled[0]).each_exiled_with().count(), 2);
    assert!(restored.memos(exiled[0]).encoded_on().is_some());
    assert!(restored.memos(exiled[0]).haunts().is_some());
    assert_eq!(restored.exiling_cards(exiled[0]).collect::<Vec<_>>(), [by]);
}

/// The Tarrasque that was taken as a spell keeps haste and ward in a rebuilt game.
#[test]
fn a_checkpoint_keeps_that_a_taken_spell_was_cast() {
    use super::{Checkpoint, Memo};
    use vellum_engine::Seat;
    use vellum_engine::state::Zone;

    let (table, mut start) = counter_game();
    start.board().begin_before_turn(2, Seat::P1);
    let slot = start.library(Seat::P0)[0];
    start.board().place(slot, Zone::Battlefield).unwrap();
    let taken = Memo::SpellTakenFrom(Seat::P1);
    start.board().remember(slot, taken).unwrap();
    let file = serde_json::to_vec(&Checkpoint::of(&table, &start)).unwrap();
    let loaded: Checkpoint = serde_json::from_slice(&file).unwrap();
    let (_, mut restored) = counter_game();
    loaded.arrange(&table, &mut restored, 5).unwrap();
    let permanent = restored.in_zone(Zone::Battlefield).sorted(|slot| slot)[0];
    assert!(restored.was_cast_by_anyone(permanent));
    assert!(!restored.was_cast(permanent));
}
