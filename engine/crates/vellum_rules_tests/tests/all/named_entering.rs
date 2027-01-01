//! A card name chosen as a permanent enters, among the names of cards of a kind, and the
//! spells with that name that can't be cast, as Meddling Mage's "As this creature enters,
//! choose a nonland card name. Spells with the chosen name can't be cast." A catalog of names
//! longer than one decision holds is asked a page at a time, by a permanent spell as it
//! resolves and by a land as it is played, and the game stays in the small layout. A game of
//! several decks has more names than a byte numbers, and each is still offered.

use vellum_card::definition::Shape;
use vellum_card::{Castings, FaceIx, Governed, Named, Players, Replacement, RuleChange, When};
use vellum_kernel::chosen::{ANOTHER, ChosenValue};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use super::named::{EIGHTY, NONLAND, naming, offered};
use super::target_chosen_by_another::{self as pods, Pod};
use crate::Other as _;
use crate::facade::card::{Ability, CardDef, ChosenKind, Face, Purpose, Types};
use crate::facade::decision::{Choice, OPTIONS, Opt};
use crate::facade::ids::Seat;
use crate::facade::layout::Small;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Decision, DecisionKind, GameTable, Large, Profile, Scratch, State, TurnStep,
};

/// "Spells with the chosen name can't be cast."
static CANT_CAST_NAMED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::CastNamed(Named::Chosen),
    when: When::Never,
};

/// Meddling Mage's text, as a creature with no cost.
static MAGE: CardDef = vellum_card::definition::card(
    "Test Mage",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::replacing(&Replacement::choose_name_as_enters_among(&NONLAND)),
            Ability::rule_change(&CANT_CAST_NAMED),
        ])],
);

/// A land that chooses a nonland card name as it enters, and stops spells with that name.
static WARD: CardDef = vellum_card::definition::card(
    "Test Ward",
    &[Face::EMPTY.types(Types::LAND).abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&NONLAND)),
        Ability::rule_change(&CANT_CAST_NAMED),
    ])],
);

static CARDS: [&CardDef; 83] = {
    let mut all: [&CardDef; 83] = [&LAND; 83];
    all[1] = &MAGE;
    all[2] = &WARD;
    let mut i = 0;
    while i < EIGHTY.len() {
        all[3 + i] = &EIGHTY[i];
        i += 1;
    }
    all
};

static TABLE: CardTable = CardTable::new(&CARDS);

/// A deck of two Mages, two Wards, lands and forty of the eighty names, from the `first`th.
const fn forty_names(first: usize) -> [(u8, &'static str); 43] {
    let mut deck = [(1, ""); 43];
    deck[0] = (2, MAGE.name);
    deck[1] = (2, WARD.name);
    deck[2] = (4, LAND.name);
    let mut i = 0;
    while i < 40 {
        deck[3 + i] = (1, EIGHTY[first + i].name);
        i += 1;
    }
    deck
}

const FIRST_FORTY: [(u8, &str); 43] = forty_names(0);
const LAST_FORTY: [(u8, &str); 43] = forty_names(40);

/// A game of the two decks of forty names each, eighty-one nonland names in all, at the
/// precombat main phase of the player with the first forty, and the nonland names in the
/// order the catalog offers them.
fn game() -> (Game, Vec<String>) {
    let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [&FIRST_FORTY, &LAST_FORTY]).unwrap();
    let catalog: Vec<String> = ChosenValue::<Small>::candidates(&t, ChosenKind::CardName)
        .filter(|&n| n != u16::from(ANOTHER))
        .map(|n| {
            ChosenValue::<Small>::of_number(ChosenKind::CardName, n)
                .unwrap()
                .name(&t)
        })
        .filter(|name| name != LAND.name && name != WARD.name)
        .collect();
    assert_eq!(catalog.len(), 81, "the Mage and the eighty");
    let mut s: State<Small> = State::new(&t, 5, Profile::EXACT).unwrap();
    super::begin(&t, &mut s);
    let me = [crate::facade::Seat::P0, crate::facade::Seat::P1]
        .into_iter()
        .find(|&seat| {
            let library = s.zone(crate::facade::state::ZoneKey::Of(seat, Zone::Library));
            super::fixture_slots(library).any(|slot| s.definition_name(&t, slot) == EIGHTY[0].name)
        })
        .unwrap();
    let mut game = Game {
        t,
        s,
        x: Scratch::new(),
        me,
        them: me.other(),
    };
    game.main(me);
    (game, catalog)
}

/// Answers the first page with "another card", checking that it offers the catalog's first
/// names and no land's, then names `name` on the second page, which offers the rest.
fn name_on_the_second_page(game: &mut Game, catalog: &[String], name: &str) {
    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::CardNameOfKind);
    let first = offered(&game.t, &d);
    assert_eq!(first.len(), OPTIONS);
    assert_eq!(first[..OPTIONS - 1], catalog[..OPTIONS - 1]);
    assert_eq!(first.last().map(String::as_str), Some("Another card"));
    game.choose(naming(&game.t, &d, "Another card"));

    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::CardNameOfKind, "the second page");
    let second = offered(&game.t, &d);
    assert_eq!(second[..second.len() - 1], catalog[OPTIONS - 1..]);
    assert_eq!(second.last().map(String::as_str), Some("Another card"));
    for land in [LAND.name, WARD.name] {
        assert!(!second.iter().any(|n| n == land), "{land} is offered");
    }
    game.choose(naming(&game.t, &d, name));
}

/// The opponent may cast a card of `other`'s name and not one of the name chosen.
fn only_the_chosen_name_is_stopped(game: &mut Game, chosen: &str, other: &str) {
    let them = game.them;
    let stopped = game.give(them, chosen, Zone::Hand);
    let free = game.give(them, other, Zone::Hand);
    game.main(them);
    assert!(!game.offers_cast(stopped), "{chosen} can't be cast");
    assert!(game.offers_cast(free), "{other} can be cast");
}

#[test]
fn a_permanent_names_a_nonland_card_from_a_long_catalog_in_pages() {
    let (mut game, catalog) = game();
    let late = EIGHTY[79].name;
    let mage = game.give(game.me, MAGE.name, Zone::Hand);
    game.pick(cast(mage));
    game.pass_both();
    name_on_the_second_page(&mut game, &catalog, late);
    assert_eq!(game.s.object(mage).zone(), Zone::Battlefield);
    only_the_chosen_name_is_stopped(&mut game, late, EIGHTY[40].name);
}

#[test]
fn a_played_land_names_a_nonland_card_from_a_long_catalog_in_pages() {
    let (mut game, catalog) = game();
    let late = EIGHTY[79].name;
    let ward = game.give(game.me, WARD.name, Zone::Hand);
    game.pick(Opt::PlayLand(ward));
    name_on_the_second_page(&mut game, &catalog, late);
    assert_eq!(game.s.object(ward).zone(), Zone::Battlefield);
    only_the_chosen_name_is_stopped(&mut game, late, EIGHTY[40].name);
}

/// How many one-faced cards of their own names the decks of a multiplayer game hold.
const MANY: usize = 300;

static MANY_NAMES: [[u8; 13]; MANY] = {
    let mut names = [*b"Test Late 000"; MANY];
    let mut i = 0;
    while i < MANY {
        names[i][10] = b'0' + (i / 100) as u8;
        names[i][11] = b'0' + (i / 10 % 10) as u8;
        names[i][12] = b'0' + (i % 10) as u8;
        i += 1;
    }
    names
};

const fn many_name(i: usize) -> &'static str {
    match str::from_utf8(&MANY_NAMES[i]) {
        Ok(name) => name,
        Err(_) => panic!("ASCII"),
    }
}

const SORCERY: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::SORCERY);

static MANY_CARDS: [CardDef; MANY] = {
    let mut cards = [const { vellum_card::definition::card("", &[SORCERY]) }; MANY];
    let mut i = 0;
    while i < MANY {
        cards[i].name = many_name(i);
        i += 1;
    }
    cards
};

/// Its halves are two names, and the second is numbered after every card of the game.
static SPLIT: CardDef = CardDef {
    name: "Test Left // Test Right",
    shape: Shape::Split { fuse: false },
    faces: &[
        Face {
            name: "Test Left",
            ..SORCERY
        },
        Face {
            name: "Test Right",
            ..SORCERY
        },
    ],
    tokens: &[],
};

/// Alhammarret, High Arbiter's text, as a creature with no cost.
static ARBITER: CardDef = vellum_card::definition::card(
    "Test Arbiter",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(5, 5)
        .abilities(&[
            Ability::replacing(&Replacement::name_from_hands_as_enters(&NONLAND)),
            Ability::rule_change(&RuleChange {
                players: Players::EachOpponent,
                ..CANT_CAST_NAMED
            }),
        ])],
);

static POD_CARDS: [&CardDef; MANY + 4] = {
    let mut all: [&CardDef; MANY + 4] = [&LAND; MANY + 4];
    all[1] = &MAGE;
    all[2] = &SPLIT;
    all[3] = &ARBITER;
    let mut i = 0;
    while i < MANY {
        all[4 + i] = &MANY_CARDS[i];
        i += 1;
    }
    all
};

static POD_TABLE: CardTable = CardTable::new(&POD_CARDS);

/// A game of three players, whose decks have [`MANY`] one-faced nonland cards between them.
fn pod() -> Pod {
    let deck = |from: usize, to: usize| -> Vec<(u8, &'static str)> {
        [LAND.name, MAGE.name, SPLIT.name, ARBITER.name]
            .into_iter()
            .zip([20, 1, 1, 1])
            .map(|(name, count)| (count, name))
            .chain((from..to).map(|i| (1, many_name(i))))
            .collect()
    };
    let (first, second) = (deck(0, MANY / 2), deck(MANY / 2, MANY));
    Pod::of_decks(&POD_TABLE, &[&first, &second, &second])
}

/// The name that option `i` of `d` offers, or `None` for "another card".
fn offered_name(g: &Pod, d: &Decision<Large>, i: u16) -> Option<&'static str> {
    let Some(Opt::Number(n)) = d.candidates.option(Choice(i)) else {
        panic!("a catalog offers numbers: {d:?}");
    };
    ChosenValue::<Large>::of_number(ChosenKind::CardName, u16::try_from(n).unwrap())
        .unwrap()
        .card_name(&g.t)
}

/// P0 casts a Mage and pages through the catalog to the page that offers `name`, or to the last
/// page for `None`, and answers it. Returns every name the pages offered up to there.
fn mage_naming(g: &mut Pod, name: Option<&str>) -> Vec<&'static str> {
    g.cast(Seat::P0, MAGE.name);
    let mut seen = Vec::new();
    loop {
        let d = g.settle();
        assert_eq!(d.prompt.purpose, Purpose::CardNameOfKind);
        let page: Vec<_> = (0..d.len() as u16)
            .map(|i| offered_name(g, &d, i))
            .collect();
        assert_eq!(page.last(), Some(&None), "\"another card\" is last");
        let names = &page[..page.len() - 1];
        assert!(names.iter().all(Option::is_some), "it is offered once");
        seen.extend(names.iter().copied().flatten());
        let last = page.len() < OPTIONS;
        let at = page.iter().position(|&offered| offered == name);
        let at = if last || name.is_some() { at } else { None };
        g.answer(Choice(at.unwrap_or(page.len() - 1) as u16));
        if at.is_some() {
            assert_eq!(g.settle().kind, DecisionKind::Priority);
            return seen;
        }
        assert!(!last, "{name:?} is not offered");
    }
}

/// The faces of a card of theirs named `name` that P1, in their own main phase, may cast. Each name
/// is asked about once: a second copy in hand is offered as the first.
fn p1_may_cast(g: &mut Pod, name: &str) -> Vec<FaceIx> {
    while g.s.turn().active() != Seat::P1 || g.s.turn().step() != TurnStep::PrecombatMain {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.pick(&d, Opt::Pass);
        } else {
            g.answer(Choice(0));
        }
    }
    let slot = g.give(Seat::P1, name, Zone::Hand);
    g.s.board().set_priority(Seat::P1);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, Seat::P1));
    [FaceIx::FRONT, FaceIx::BACK]
        .into_iter()
        .filter(|&face| {
            let cast = Opt::cast(slot, face, Castings::NONE);
            d.candidates.options().any(|opt| opt == cast)
        })
        .collect()
}

#[test]
fn a_multiplayer_catalog_offers_every_name_past_the_ones_a_byte_numbers() {
    let mut g = pod();
    let mut seen = mage_naming(&mut g, None);
    assert_eq!(
        seen.len(),
        MANY + 4,
        "the Mage, the Arbiter, the two halves and the rest"
    );
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), MANY + 4, "each once");
    // "Another card" is no name of the game, so it stops none.
    assert_eq!(p1_may_cast(&mut g, many_name(MANY - 1)), [FaceIx::FRONT]);
}

#[test]
fn a_name_past_the_ones_a_byte_numbers_stops_only_its_own_card() {
    // The names on both sides of the number that stands for "another card", and the last card's.
    let t = &pod().t;
    let names: Vec<_> = (ANOTHER - 1..=u8::MAX)
        .map(u16::from)
        .chain([256, 257, 258])
        .filter_map(|n| ChosenValue::<Large>::of_number(ChosenKind::CardName, n)?.card_name(t))
        .chain([many_name(MANY - 1)])
        .collect();
    assert_eq!(names.len(), 5);
    for &chosen in &names {
        let mut g = pod();
        mage_naming(&mut g, Some(chosen));
        for &name in &names {
            let castable = !p1_may_cast(&mut g, name).is_empty();
            assert_eq!(castable, name != chosen, "{name} with {chosen} named");
        }
    }
}

#[test]
fn a_second_half_numbered_after_every_card_can_be_named() {
    let mut g = pod();
    mage_naming(&mut g, Some("Test Right"));
    assert_eq!(p1_may_cast(&mut g, SPLIT.name), [FaceIx::FRONT]);
    assert_eq!(p1_may_cast(&mut g, many_name(MANY - 1)), [FaceIx::FRONT]);
    let mut g = pod();
    mage_naming(&mut g, Some(many_name(0)));
    let both = [FaceIx::FRONT, FaceIx::BACK];
    assert_eq!(p1_may_cast(&mut g, SPLIT.name), both);
}

/// P0 casts an Arbiter and picks P2's card named `name` among the cards the opponents reveal, of
/// which P1's is another. Returns the decision that is open then.
fn arbiter_picking(g: &mut Pod, name: &str) -> Decision<Large> {
    g.give(Seat::P1, MAGE.name, Zone::Hand);
    g.give(Seat::P2, name, Zone::Hand);
    g.cast(Seat::P0, ARBITER.name);
    let d = g.settle();
    assert_eq!(
        (d.kind, d.prompt.purpose, d.player),
        (DecisionKind::ChooseObject, Purpose::Choose, Seat::P0)
    );
    let card = (pods::offered(&d).into_iter())
        .find(|&slot| g.s.definition_name(&g.t, slot) == name)
        .expect("the revealed card is offered");
    pods::choose_object(g, &d, card);
    g.settle()
}

#[test]
fn a_revealed_card_numbered_past_a_byte_is_named_and_stopped() {
    let mut g = pod();
    let (last, other) = (many_name(MANY - 1), many_name(MANY - 2));
    // A card with one name leaves nothing more to ask.
    let d = arbiter_picking(&mut g, last);
    assert_eq!(d.kind, DecisionKind::Priority);
    assert_eq!(p1_may_cast(&mut g, last), []);
    assert_eq!(p1_may_cast(&mut g, other), [FaceIx::FRONT]);
}

#[test]
fn a_revealed_second_half_with_the_last_number_of_the_game_is_named_and_stopped() {
    let mut g = pod();
    let d = arbiter_picking(&mut g, SPLIT.name);
    assert_eq!(d.prompt.purpose, Purpose::CardNameOfKind);
    let halves: Vec<_> = (0..d.len() as u16)
        .map(|i| offered_name(&g, &d, i))
        .collect();
    assert_eq!(halves, [Some("Test Left"), Some("Test Right")]);
    g.answer(Choice(1));
    assert_eq!(g.settle().kind, DecisionKind::Priority);
    assert_eq!(p1_may_cast(&mut g, SPLIT.name), [FaceIx::FRONT]);
}
