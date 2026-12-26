//! Sagas with read ahead: the chapter chosen as they enter, however they enter, and which
//! chapters trigger that turn (CR 702.155, CR 715.3b).

use vellum_card::prelude::*;
use vellum_card::{LayerSpec, SubtypeWords};

use super::LAND;
use super::cast::Game;
use crate::facade::card::Purpose;
use crate::facade::state::CounterKind;
use crate::facade::table::Capability;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Slot};

const ENCHANTMENTS: Filter = Filter::Types(Types::ENCHANTMENT);

const fn saga(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Saga])),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

/// A chapter each of whose numbers adds a different sum of life, so that the life gained says
/// which chapters triggered: 1 for I, 3 for II and 9 for III.
const CHAPTERS: &[Ability] = &[
    Ability::chapter(1).effect(&gain_life(you(), 1)),
    Ability::chapter(2).effect(&gain_life(you(), 3)),
    Ability::chapter(3).effect(&gain_life(you(), 9)),
];

static TOME: CardDef = card(
    "Test Tome",
    &[saga(CHAPTERS).keywords(Keywords::READ_AHEAD)],
);
static PLAIN: CardDef = card("Test Plain Saga", &[saga(CHAPTERS)]);
static PAGE: CardDef = card(
    "Test Page",
    &[saga(&[Ability::chapter(1).effect(&gain_life(you(), 1))]).keywords(Keywords::READ_AHEAD)],
);

/// A land that is a Saga, as Urza's Saga is.
static ARCHIPELAGO: CardDef = card(
    "Test Archipelago",
    &[Face {
        types: Types::ENCHANTMENT.union(Types::LAND),
        has_mana_cost: false,
        ..saga(CHAPTERS)
    }],
);
/// "You may have this land enter as a copy of any enchantment on the battlefield."
static MIRROR: CardDef = card(
    "Test Mirror",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::replacing(&Replacement::enter_as_copy(
            &ENCHANTMENTS,
            None,
        ))],
        ..Face::EMPTY
    }],
);

const fn sorcery(ability: &'static [Ability]) -> Face {
    Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: ability,
        ..Face::EMPTY
    }
}

/// "Put a lore counter on target enchantment."
static INK: CardDef = card(
    "Test Ink",
    &[sorcery(&[Ability::spell()
        .target(&TargetSpec::permanent(ENCHANTMENTS))
        .effect(&add_counters(target(), CounterKind::Lore, 1))])],
);
/// "Put two lore counters on target enchantment."
static BLOT: CardDef = card(
    "Test Blot",
    &[sorcery(&[Ability::spell()
        .target(&TargetSpec::permanent(ENCHANTMENTS))
        .effect(&add_counters(target(), CounterKind::Lore, 2))])],
);
/// "Create a token that's a copy of target enchantment."
static COPYIST: CardDef = card(
    "Test Copyist",
    &[sorcery(&[Ability::spell()
        .target(&TargetSpec::permanent(ENCHANTMENTS))
        .effect(&create_copy(you(), target()))])],
);
/// "Return all enchantment cards from all graveyards to the battlefield."
static ARCHIVE: CardDef = card(
    "Test Archive",
    &[sorcery(&[Ability::spell().effect(&return_to_battlefield(
        Objects::All {
            zone: Zone::Graveyard,
            filter: ENCHANTMENTS,
        },
    ))])],
);
/// "Enchantments have read ahead."
static READER: CardDef = card(
    "Test Reader",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: ENCHANTMENTS,
            },
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::READ_AHEAD)],
        })],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TOME,
    &PLAIN,
    &PAGE,
    &INK,
    &BLOT,
    &COPYIST,
    &ARCHIVE,
    &READER,
    &ARCHIPELAGO,
    &MIRROR,
]);

fn game(cards: &'static CardTable, deck: &Decklist) -> Game {
    Game::with(cards, deck, Profile::EXACT)
}

fn reading() -> Game {
    game(
        &CARDS,
        &[
            (30, "Test Land"),
            (3, "Test Tome"),
            (1, "Test Plain Saga"),
            (1, "Test Page"),
            (1, "Test Ink"),
            (1, "Test Blot"),
            (1, "Test Copyist"),
            (1, "Test Archive"),
            (1, "Test Reader"),
            (2, "Test Archipelago"),
            (1, "Test Mirror"),
        ],
    )
}

fn cast(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    slot
}

/// Answers the question of which chapter to start on, asked of `g.me` with `last` answers.
fn start_on(g: &mut Game, last: usize, chapter: u8) {
    let d = g.decide();
    assert_eq!(
        (d.player, d.prompt.purpose, d.len()),
        (g.me, Purpose::ReadAhead, last),
        "{d:?}"
    );
    g.pick(Opt::Number(chapter));
}

/// The life `g.me` has gained once the stack is empty.
fn gained(g: &mut Game) -> i32 {
    loop {
        let d = g.current();
        if d.kind == DecisionKind::TriggerOrder {
            g.choose(crate::facade::Choice(0));
        } else if g.s.stack().is_empty() {
            break;
        } else {
            g.pass_both();
        }
    }
    i32::from(g.s.player(g.me).life()) - 20
}

fn lore(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CounterKind::Lore)
}

#[test]
fn only_the_chosen_chapter_triggers_as_the_saga_enters() {
    for (chapter, life) in [(1, 1), (2, 3), (3, 9)] {
        let mut g = reading();
        let tome = cast(&mut g, TOME.name);
        g.pass_both();
        start_on(&mut g, 3, chapter);
        assert_eq!(lore(&g, tome), chapter);
        assert_eq!(gained(&mut g), life, "chapter {chapter}");
        g.decide();
        // Its last chapter ends the Saga as any other's does.
        assert_eq!(g.s.permanent_at(tome).is_none(), chapter == 3);
    }
}

/// CR 702.155a counts the lore counters as they are, so a counter put on the Saga the turn it
/// entered triggers the chapter of the new number alone.
#[test]
fn a_lore_counter_put_on_it_the_same_turn_triggers_the_next_chapter() {
    let mut g = reading();
    cast(&mut g, TOME.name);
    g.pass_both();
    start_on(&mut g, 3, 1);
    assert_eq!(gained(&mut g), 1);
    cast(&mut g, INK.name);
    g.pass_both();
    assert_eq!(gained(&mut g), 1 + 3);
}

/// On a later turn it crosses chapters as a Saga without read ahead does.
#[test]
fn a_later_turn_crosses_every_chapter() {
    for (entered_now, life) in [(false, 3 + 9), (true, 9)] {
        let mut g = reading();
        let tome = g.give(g.me, TOME.name, Zone::Battlefield);
        let entered = vellum_kernel::trackers::Tracker::EnteredThisTurn;
        g.s.board().set_tracked(tome, entered, entered_now);
        g.s.board()
            .set_counters(tome, CounterKind::Lore, 1)
            .unwrap();
        cast(&mut g, BLOT.name);
        g.pass_both();
        assert_eq!(lore(&g, tome), 3);
        assert_eq!(gained(&mut g), life, "entered this turn: {entered_now}");
    }
}

/// A token that is a copy has read ahead, and its controller chooses for it. No player sees the
/// token yet, so the question is about the Saga it copies, whose face says the chapters.
#[test]
fn a_token_copy_starts_on_a_chapter_of_its_own() {
    let mut g = reading();
    let tome = g.give(g.them, TOME.name, Zone::Battlefield);
    g.s.board()
        .set_counters(tome, CounterKind::Lore, 1)
        .unwrap();
    cast(&mut g, COPYIST.name);
    g.pass_both();
    assert_eq!(g.decide().about.sole(), Some(tome));
    start_on(&mut g, 3, 2);
    assert_eq!(gained(&mut g), 3);
    assert_eq!(lore(&g, tome), 1);
}

/// Sagas that enter together are each asked about.
#[test]
fn two_sagas_that_enter_together_each_start_on_a_chapter() {
    let mut g = reading();
    let tomes = [0; 2].map(|_| g.give(g.me, TOME.name, Zone::Graveyard));
    cast(&mut g, ARCHIVE.name);
    g.pass_both();
    start_on(&mut g, 3, 1);
    start_on(&mut g, 3, 2);
    let mut found = tomes.map(|slot| lore(&g, slot));
    found.sort_unstable();
    assert_eq!(found, [1, 2]);
    assert_eq!(gained(&mut g), 1 + 3);
}

/// A number between one and one is no choice.
#[test]
fn a_saga_with_one_chapter_asks_nothing() {
    let mut g = reading();
    cast(&mut g, PAGE.name);
    g.pass_both();
    assert_eq!(gained(&mut g), 1);
}

/// What the Saga would have on the battlefield says whether it has read ahead (see CR 614.12).
#[test]
fn a_saga_given_read_ahead_starts_on_a_chapter() {
    let mut g = reading();
    cast(&mut g, PLAIN.name);
    g.pass_both();
    assert_eq!(gained(&mut g), 1);

    let mut g = reading();
    g.give(g.me, READER.name, Zone::Battlefield);
    g.current();
    cast(&mut g, PLAIN.name);
    g.pass_both();
    start_on(&mut g, 3, 2);
    assert_eq!(gained(&mut g), 3);
}

/// A land is asked about before it moves, and only a Saga that has read ahead is.
#[test]
fn a_played_land_given_read_ahead_starts_on_a_chapter() {
    let mut g = reading();
    let land = g.give(g.me, ARCHIPELAGO.name, Zone::Hand);
    g.pick(Opt::PlayLand(land));
    assert_eq!(lore(&g, land), 1);

    for (chapter, life) in [(1, 1), (2, 3), (3, 9)] {
        let mut g = reading();
        g.give(g.me, READER.name, Zone::Battlefield);
        g.current();
        let plain = g.give(g.me, LAND.name, Zone::Hand);
        let land = g.give(g.me, ARCHIPELAGO.name, Zone::Hand);
        g.pick(Opt::PlayLand(land));
        assert_eq!(g.decide().about.sole(), Some(land));
        start_on(&mut g, 3, chapter);
        assert_eq!(lore(&g, land), chapter);
        assert_eq!(gained(&mut g), life, "chapter {chapter}");
        // It was the land play of the turn.
        let d = g.decide();
        assert!(super::cast::index_of(&d, Opt::PlayLand(plain)).is_none());
    }
}

/// A land that enters as a copy of a Saga chooses what to copy, and then its chapter.
#[test]
fn a_played_land_that_copies_a_saga_starts_on_a_chapter() {
    let mut g = reading();
    g.give(g.me, READER.name, Zone::Battlefield);
    let saga = g.give(g.them, ARCHIPELAGO.name, Zone::Battlefield);
    g.s.board()
        .set_counters(saga, CounterKind::Lore, 1)
        .unwrap();
    g.current();
    let land = g.give(g.me, MIRROR.name, Zone::Hand);
    g.pick(Opt::PlayLand(land));
    g.pick(Opt::Object(saga));
    start_on(&mut g, 3, 2);
    assert_eq!(lore(&g, land), 2);
    assert_eq!(gained(&mut g), 3);
}

/// A game with no card that has or gives read ahead keeps nothing for it.
#[test]
fn a_game_without_read_ahead_has_no_capability_for_it() {
    static WITHOUT: CardTable = CardTable::new(&[&LAND, &PLAIN]);
    let g = game(&WITHOUT, &[(30, "Test Land"), (4, "Test Plain Saga")]);
    for capability in [
        Capability::ReadAhead,
        Capability::EnteredThisTurn,
        Capability::ChoosesAsEnters,
        Capability::ChoosesAsSpellResolves,
    ] {
        assert!(!g.t.can(capability), "{capability:?}");
    }
    let g = reading();
    assert!(g.t.can(Capability::ReadAhead) && g.t.can(Capability::EnteredThisTurn));
}
