//! "Creatures with islandwalk can be blocked as though they didn't have islandwalk."
//! ([`Governed::BlockDespite`]): it is said of the blockers of every player and of that landwalk
//! alone, and a text change of the permanent changes which landwalk it names.

use vellum_card::{
    Ability, CardDef, Face, Governed, Keywords, Players, RuleChange, Subtype, Subtypes, TextWord,
    Types, When,
};
use vellum_kernel::format::Format;

use crate::LAND;
use crate::events::BEAR;
use crate::facade::combat::can_block;
use crate::facade::ids::Seat;
use crate::facade::layout::Large;
use crate::facade::state::{Continuous, Duration, TurnStep, Zone, ZoneKey};
use crate::facade::{CardTable, Decklist, GameTable, Profile, State};

const BODY: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2);

static ISLANDWALKER: CardDef =
    vellum_card::card("Test Islandwalker", &[BODY.keywords(Keywords::ISLANDWALK)]);
static SWAMPWALKER: CardDef =
    vellum_card::card("Test Swampwalker", &[BODY.keywords(Keywords::SWAMPWALK)]);
static BOTH_WALKS: CardDef = vellum_card::card(
    "Test Two Walks",
    &[BODY.keywords(Keywords::ISLANDWALK.union(Keywords::SWAMPWALK))],
);

const fn despite(walk: Keywords) -> RuleChange {
    RuleChange {
        players: Players::EachPlayer,
        what: Governed::BlockDespite(walk),
        when: When::AsUsual,
    }
}

static DESPITE_ISLANDWALK: RuleChange = despite(Keywords::ISLANDWALK);
static DESPITE_SWAMPWALK: RuleChange = despite(Keywords::SWAMPWALK);

static UNDERTOW: CardDef = vellum_card::card(
    "Test Undertow",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&DESPITE_ISLANDWALK)])],
);
/// The rule as a creature says it, which then blocks an islandwalker but no other one.
static WADER: CardDef = vellum_card::card(
    "Test Wader",
    &[BODY.abilities(&[Ability::rule_change(&DESPITE_ISLANDWALK)])],
);
static MIRE: CardDef = vellum_card::card(
    "Test Mire",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&DESPITE_SWAMPWALK)])],
);

const fn land(subtype: &'static [Subtype]) -> Face {
    Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(subtype))
}
static ISLE: CardDef = vellum_card::card("Test Isle", &[land(&[Subtype::Island])]);
static BOG: CardDef = vellum_card::card("Test Bog", &[land(&[Subtype::Swamp])]);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &ISLANDWALKER,
    &SWAMPWALKER,
    &BOTH_WALKS,
    &UNDERTOW,
    &WADER,
    &MIRE,
    &ISLE,
    &BOG,
]);

const DECK: &Decklist = &[
    (1, BEAR.name),
    (1, ISLANDWALKER.name),
    (1, SWAMPWALKER.name),
    (1, BOTH_WALKS.name),
    (1, UNDERTOW.name),
    (1, WADER.name),
    (1, MIRE.name),
    (1, ISLE.name),
    (1, BOG.name),
    (9, LAND.name),
];

struct Table {
    t: GameTable,
    s: State<Large>,
}

type Slot = <Large as crate::facade::layout::Layout>::Slot;

impl Table {
    /// Three players, as the first one's attack on the third, who controls an Island and a Swamp,
    /// is about to be blocked.
    fn new() -> Self {
        let decks = [DECK; 3];
        let sideboards: [&Decklist; 3] = [&[]; 3];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::DeclareBlockers);
        let mut table = Table { t, s };
        table.put(Seat::P2, ISLE.name);
        table.put(Seat::P2, BOG.name);
        table
    }

    fn put(&mut self, owner: Seat, name: &str) -> Slot {
        let (s, t) = (&mut self.s, &self.t);
        let cards =
            s.zone(ZoneKey::Of(owner, Zone::Library)) | s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| s.definition_name(t, slot) == name)
            .expect("a card of that name");
        s.board().place(slot, Zone::Battlefield).unwrap();
        crate::facade::rederive(s, t).unwrap();
        slot
    }

    /// The first player's creature `name`, attacking the third player.
    fn attacker(&mut self, name: &str) -> Slot {
        let slot = self.put(Seat::P0, name);
        let permanent = self.s.permanent_at(slot).unwrap();
        self.s.declare_attacker(permanent, Seat::P2);
        slot
    }

    fn blocks(&self, blocker: Slot, attackers: [Slot; 3]) -> [bool; 3] {
        attackers.map(|attacker| can_block(&self.s, &self.t, blocker, attacker))
    }
}

/// The islandwalker, the swampwalker and the creature with both abilities.
fn attackers(table: &mut Table) -> [Slot; 3] {
    [ISLANDWALKER.name, SWAMPWALKER.name, BOTH_WALKS.name].map(|name| table.attacker(name))
}

#[test]
fn only_the_landwalk_it_names_is_ignored_whoever_controls_it() {
    for sayer in [Seat::P0, Seat::P1, Seat::P2] {
        let mut table = Table::new();
        let attackers = attackers(&mut table);
        let bear = table.put(Seat::P2, BEAR.name);
        assert_eq!(table.blocks(bear, attackers), [false; 3]);
        table.put(sayer, UNDERTOW.name);
        assert_eq!(
            table.blocks(bear, attackers),
            [true, false, false],
            "{sayer:?}"
        );
        let keywords = table.s.derived(attackers[0]).keywords;
        assert!(
            keywords.contains(Keywords::ISLANDWALK),
            "it keeps the ability"
        );
    }
}

#[test]
fn two_permanents_each_take_away_the_one_they_name() {
    let mut table = Table::new();
    let attackers = attackers(&mut table);
    let bear = table.put(Seat::P2, BEAR.name);
    table.put(Seat::P0, UNDERTOW.name);
    table.put(Seat::P1, MIRE.name);
    assert_eq!(table.blocks(bear, attackers), [true; 3]);
}

/// The creature that says it is one of the blockers, and is no better at it than the others.
#[test]
fn a_creature_that_says_it_blocks_no_other_landwalk() {
    let mut table = Table::new();
    let attackers = attackers(&mut table);
    let bear = table.put(Seat::P2, BEAR.name);
    let wader = table.put(Seat::P2, WADER.name);
    assert_eq!(table.blocks(wader, attackers), [true, false, false]);
    assert_eq!(table.blocks(bear, attackers), [true, false, false]);
}

/// Magical Hack (see CR 612.1).
#[test]
fn a_text_change_changes_the_landwalk_it_names() {
    let mut table = Table::new();
    let attackers = attackers(&mut table);
    let bear = table.put(Seat::P2, BEAR.name);
    let undertow = table.put(Seat::P1, UNDERTOW.name);
    let change = TextWord::LandType(Subtype::Island)
        .to(TextWord::LandType(Subtype::Swamp))
        .unwrap();
    let (s, t) = (&mut table.s, &table.t);
    let source = s.definition(undertow).record(t).0;
    let of = s.object_ref(undertow);
    s.start_effect(source, Continuous::Text(of, change), Duration::Indefinite)
        .unwrap();
    crate::facade::rederive(s, t).unwrap();
    assert_eq!(table.blocks(bear, attackers), [false, true, false]);
}
