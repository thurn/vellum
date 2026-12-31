//! Attraction decks (CR 718): opening Attractions in order, an entry that is prevented, the
//! junkyard a card with an Astrotorium back goes to instead of a hand, library or graveyard, the
//! lights each printing keeps, and what nobody knows of the deck.

mod visits;

use self::visits::{D_SIX, LISTENER, ROLLER, SAGA, TAPPER, TARGET};
use crate::LAND;
use crate::facade::card::{
    Ability, CardDef, Effect, Face, FaceIx, ManaCost, Players, Purpose, Replacement, Subject,
    Subtype, SubtypeWords, Subtypes, Trigger, TriggerEvent, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{LargeCardIx, Seat};
use crate::facade::replacement::event::{self, Entry, Reason, Sink};
use crate::facade::rng::SplitMix64;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zones::attractions::visit;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, Game, GameTable, Large, Layout,
    Observation, Opt, Profile, Replay, Scratch, Small, State, Step, apply, bitboard::Bitboard,
    next,
};
use vellum_card::effect::build::{
    destroy, draw, gain_life, may, open_attractions, permanents, sequence, you,
};
use vellum_card::{
    AttractionCard, AttractionPrint, Lights, Supplement, phrases::visit as visit_ability,
};
use vellum_kernel::Misfit;
use vellum_kernel::attractions::AttractionPlace;

type Slot = <Large as Layout>::Slot;

/// "Visit — Draw a card."
static BOOTH: CardDef = vellum_card::card(
    "Test Booth",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Attraction])),
        abilities: &[visit_ability(&draw(you(), 1))],
        ..Face::EMPTY
    }],
);

/// "Visit — You gain 1 life."
static WHEEL: CardDef = vellum_card::card(
    "Test Wheel",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Attraction])),
        abilities: &[visit_ability(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

/// "Open two Attractions."
static OPENER: CardDef = vellum_card::card(
    "Test Opener",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(0, [0; 6]),
        abilities: &[Ability::spell().effect(&open_attractions(Players::You, 2))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Open an Attraction. You may draw a card."
static OPEN_AND_ASK: CardDef = vellum_card::card(
    "Test Open and Ask",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(0, [0; 6]),
        abilities: &[Ability::spell().effect(&OPEN_THEN_DRAW)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static OPEN_THEN_DRAW: Effect = sequence(&[
    open_attractions(Players::You, 1),
    may(you(), &draw(you(), 1)),
]);

/// "Each opponent opens an Attraction. You may draw a card."
static OPPONENTS_OPEN: CardDef = vellum_card::card(
    "Test Opponents Open",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(0, [0; 6]),
        abilities: &[Ability::spell().effect(&OPPONENTS_OPEN_THEN_DRAW)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static OPPONENTS_OPEN_THEN_DRAW: Effect = sequence(&[
    open_attractions(Players::EachOpponent, 1),
    may(you(), &draw(you(), 1)),
]);

/// "Whenever you open an Attraction, you gain 10 life. Whenever an artifact dies, you gain 100
/// life."
static WATCHER: CardDef = vellum_card::card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::opens_attraction(Players::You))
                .effect(&gain_life(you(), 10)),
            Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                Subject::A(Filter::Types(Types::ARTIFACT)),
            ))
            .effect(&gain_life(you(), 100)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If a card would be put into a graveyard from anywhere, exile it instead."
static REST: CardDef = vellum_card::card(
    "Test Rest",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            Zone::Graveyard,
            Zone::Exile,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If a permanent would enter the battlefield, exile it instead."
static GATE: CardDef = vellum_card::card(
    "Test Gate",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            Zone::Battlefield,
            Zone::Exile,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Destroy all artifacts."
static WRECK: CardDef = vellum_card::card(
    "Test Wreck",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::new(0, [0; 6]),
        abilities: &[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ARTIFACT))))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CATALOG: &[AttractionCard] = &[
    printing("Test Booth", "1a", 0b00_0010),
    printing("Test Booth", "1b", 0b10_0000),
    printing("Test Wheel", "2a", 0b10_0010),
];
const TWO: AttractionPrint = AttractionPrint(0);
const SIX: AttractionPrint = AttractionPrint(1);
const BOTH: AttractionPrint = AttractionPrint(2);

const fn printing(name: &'static str, number: &'static str, lights: u8) -> AttractionCard {
    AttractionCard {
        name,
        set: "tst",
        number,
        lights: Lights::from_mask(lights),
    }
}

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BOOTH,
    &WHEEL,
    &OPENER,
    &WATCHER,
    &REST,
    &GATE,
    &WRECK,
    &LISTENER,
    &ROLLER,
    &D_SIX,
    &SAGA,
    &TAPPER,
    &TARGET,
    &OPEN_AND_ASK,
    &OPPONENTS_OPEN,
])
.with_attractions(CATALOG);

const LIBRARY: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Opener"),
    (1, "Test Watcher"),
    (1, "Test Rest"),
    (1, "Test Gate"),
    (1, "Test Wreck"),
    (1, "Test Visit Listener"),
    (3, "Test Visit Roller"),
    (1, "Test D6"),
    (1, "Test Saga"),
    (1, "Test Tapper"),
    (4, "Test Target"),
    (1, "Test Open and Ask"),
    (1, "Test Opponents Open"),
];

/// A table whose first player brings `prints` and nobody else brings any.
fn table(seats: usize, prints: &[AttractionPrint]) -> GameTable {
    GameTable::with_supplements(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        &vec![LIBRARY; seats],
        &[],
        &[],
        &[],
        &[Supplement {
            attractions: prints,
            sheets: &[],
        }],
    )
    .unwrap()
}

/// A game in the first main phase of its first player, whose Attraction deck is `prints` in order,
/// the first on top.
fn game(prints: &[AttractionPrint]) -> (GameTable, State<Large>) {
    let t = table(2, prints);
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    s.stack_attraction_decks(&t);
    while decide(&t, &mut s).kind != DecisionKind::Priority {
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    to_main(&mut s);
    (t, s)
}

/// Makes it the first player's main phase, with priority.
fn to_main(s: &mut State<Large>) {
    let mut board = s.board();
    board.set_active(Seat::P0);
    board.set_step(crate::facade::TurnStep::PrecombatMain);
    board.set_priority(Seat::P0);
}

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

/// Moves a card named `name` out of the first player's library or hand to `zone`.
fn give(t: &GameTable, s: &mut State<Large>, name: &str, zone: Zone) -> Slot {
    let hand = s.zone(ZoneKey::Of(Seat::P0, Zone::Hand));
    let slot = (s.library(Seat::P0).iter().copied())
        .chain(crate::fixture_slots(hand))
        .find(|&slot| s.definition_name(t, slot) == name)
        .expect("a card of that name");
    if s.object(slot).zone() != zone {
        s.board().place(slot, zone).unwrap();
    }
    slot
}

/// The first player casts the card in `spell`.
fn cast_card(t: &GameTable, s: &mut State<Large>, spell: Slot) {
    let d = decide(t, s);
    let cast = Opt::cast(spell, FaceIx::FRONT, crate::facade::card::Castings::NONE);
    let choice = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| d.candidates.option(c) == Some(cast))
        .expect("the card can be cast");
    apply(s, t, &mut Scratch::new(), &mut Replay, choice);
}

/// The first player casts Test Opener, and everything resolves.
fn open_two(t: &GameTable, s: &mut State<Large>) {
    to_main(s);
    let spell = give(t, s, OPENER.name, Zone::Hand);
    cast_card(t, s, spell);
    while !s.stack().is_empty() || !s.triggers().is_empty() {
        decide(t, s);
        apply(s, t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
}

/// Moves the object in `slot` through the rules.
fn put(t: &GameTable, s: &mut State<Large>, slot: Slot, to: Zone, reason: Reason) {
    event::move_one(s, t, &mut Sink::off(), slot, to, reason).unwrap();
}

/// The lights of each Attraction `player` controls, in the order they entered.
fn lights(t: &GameTable, s: &State<Large>, player: Seat) -> Vec<u8> {
    (s.battlefield().iter())
        .filter(|&&slot| s.controller(slot) == player && s.is_attraction_card(slot))
        .map(|&slot| s.attraction_lights(t, slot).mask())
        .collect()
}

#[test]
fn a_deck_starts_face_down_in_the_command_zone_and_nobody_knows_it() {
    for seats in 2..=6 {
        let t = table(seats, &[TWO, SIX, BOTH]);
        assert!(matches!(
            State::<Small>::deal(&t, 1, Profile::EXACT),
            Err(Misfit::Supplements)
        ));
        let s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
        let deck = s.attraction_deck(Seat::P0);
        assert_eq!(deck.len(), 3);
        assert!(s.command_zone().is_empty());
        for player in s.players().in_seat_order() {
            let seen = Observation::new(&s, player);
            assert!(deck.iter().all(|&slot| !seen.knows(slot)));
            if player != Seat::P0 {
                assert!(s.attraction_deck(player).is_empty());
            }
        }
    }
}

#[test]
fn an_attraction_deck_leaves_the_library_shuffle_alone() {
    let names = |t: &GameTable| {
        let s = State::<Large>::deal(t, 5, Profile::EXACT).unwrap();
        (s.players().in_seat_order())
            .map(|player| {
                (s.library(player).iter())
                    .map(|&slot| s.definition_name(t, slot))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&table(2, &[])), names(&table(2, &[TWO, SIX, BOTH])));
}

#[test]
fn two_attractions_open_in_order_and_an_empty_deck_opens_nothing() {
    let (t, mut s) = game(&[SIX, TWO, BOTH]);
    give(&t, &mut s, WATCHER.name, Zone::Battlefield);
    open_two(&t, &mut s);
    assert_eq!(lights(&t, &s, Seat::P0), [0b10_0000, 0b00_0010]);
    assert_eq!(s.attraction_deck(Seat::P0).len(), 1);
    assert_eq!(s.player(Seat::P0).life(), 40, "one trigger for each opened");
    open_two(&t, &mut s);
    assert_eq!(lights(&t, &s, Seat::P0).last(), Some(&0b10_0010));
    assert_eq!(s.player(Seat::P0).life(), 50, "the second found no card");
    open_two(&t, &mut s);
    assert_eq!(lights(&t, &s, Seat::P0).len(), 3);
    assert_eq!(s.player(Seat::P0).life(), 50);
}

#[test]
fn an_attraction_kept_off_the_battlefield_was_not_opened() {
    let (t, mut s) = game(&[SIX, TWO, BOTH]);
    give(&t, &mut s, WATCHER.name, Zone::Battlefield);
    give(&t, &mut s, GATE.name, Zone::Battlefield);
    open_two(&t, &mut s);
    assert!(lights(&t, &s, Seat::P0).is_empty());
    assert_eq!(s.in_zone(Zone::Exile).count(), 2);
    assert_eq!(s.attraction_deck(Seat::P0).len(), 1);
    assert_eq!(s.player(Seat::P0).life(), 20);
}

#[test]
fn a_player_without_a_deck_opens_nothing() {
    let (t, mut s) = game(&[]);
    give(&t, &mut s, WATCHER.name, Zone::Battlefield);
    open_two(&t, &mut s);
    assert!(lights(&t, &s, Seat::P0).is_empty());
    assert_eq!(s.player(Seat::P0).life(), 20);
}

#[test]
fn a_destroyed_attraction_goes_to_its_owners_junkyard_and_does_not_die() {
    let (t, mut s) = game(&[TWO, SIX, BOTH]);
    open_two(&t, &mut s);
    let watcher = give(&t, &mut s, WATCHER.name, Zone::Battlefield);
    let slot = s.battlefield()[0];
    assert!(s.is_attraction_card(slot) && slot != watcher);
    s.board().set_controller(slot, Seat::P1);
    put(&t, &mut s, slot, Zone::Graveyard, Reason::Destroy);
    assert!(s.triggers().is_empty(), "it was never put into a graveyard");
    assert_eq!(s.junkyard(Seat::P0), [slot]);
    assert!(s.junkyard(Seat::P1).is_empty());
    assert!(s.command_zone().contains(slot));
    assert_eq!(s.attraction_deck(Seat::P0).len(), 1, "apart from the deck");
    assert_eq!(s.attraction_place(slot), Some(AttractionPlace::Junkyard));
}

#[test]
fn a_hand_or_library_never_gets_an_attraction() {
    for (to, reason) in [
        (Zone::Hand, Reason::Effect),
        (Zone::Library, Reason::Effect),
        (Zone::Graveyard, Reason::Sacrifice),
    ] {
        let (t, mut s) = game(&[TWO, SIX]);
        open_two(&t, &mut s);
        let slot = s.battlefield()[0];
        put(&t, &mut s, slot, to, reason);
        assert_eq!(s.junkyard(Seat::P0), [slot], "{to:?}");
    }
}

#[test]
fn an_exiled_attraction_stays_exiled_and_returns_with_its_own_lights() {
    let (t, mut s) = game(&[SIX, TWO]);
    open_two(&t, &mut s);
    give(&t, &mut s, WATCHER.name, Zone::Battlefield);
    let slot = s.battlefield()[0];
    put(&t, &mut s, slot, Zone::Exile, Reason::Exile);
    assert_eq!(s.object(slot).zone(), Zone::Exile);
    let entry = Entry::default();
    let returning = Bitboard::single(slot);
    let to = Zone::Battlefield;
    event::move_batch(
        &mut s,
        &t,
        &mut Sink::off(),
        returning,
        to,
        Reason::Return,
        entry,
    )
    .unwrap();
    assert_eq!(s.attraction_lights(&t, slot).mask(), 0b10_0000);
    assert!(s.triggers().is_empty(), "it was not opened");
    put(&t, &mut s, slot, Zone::Graveyard, Reason::Destroy);
    assert_eq!(s.junkyard(Seat::P0), [slot]);
}

/// The controller chooses between exile and the junkyard (CR 616.1), and either settles the move,
/// since exile is a zone that such a card may go to (CR 718.6).
#[test]
fn another_replacement_competes_with_the_junkyard() {
    for choice in [0, 1] {
        let (t, mut s) = game(&[SIX]);
        open_two(&t, &mut s);
        let slot = s.battlefield()[0];
        give(&t, &mut s, REST.name, Zone::Battlefield);
        to_main(&mut s);
        let spell = give(&t, &mut s, WRECK.name, Zone::Hand);
        cast_card(&t, &mut s, spell);
        let mut asked = 0;
        while !s.stack().is_empty() {
            let d = decide(&t, &mut s);
            let replacing = d.prompt.purpose == Purpose::Replace;
            if replacing {
                assert_eq!((d.player, d.len()), (Seat::P0, 2));
                asked += 1;
            }
            let answer = Choice(if replacing { choice } else { 0 });
            apply(&mut s, &t, &mut Scratch::new(), &mut Replay, answer);
        }
        assert_eq!(asked, 1);
        let expected = [Zone::Exile, Zone::Command][usize::from(choice)];
        assert_eq!(s.object(slot).zone(), expected);
        assert_eq!(s.junkyard(Seat::P0).is_empty(), expected == Zone::Exile);
    }
}

#[test]
fn a_leaving_player_takes_both_piles() {
    let t = table(3, &[SIX, TWO, BOTH]);
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    while decide(&t, &mut s).kind != DecisionKind::Priority {
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    let top = s.attraction_deck(Seat::P0)[0];
    put(&t, &mut s, top, Zone::Battlefield, Reason::Effect);
    put(&t, &mut s, top, Zone::Graveyard, Reason::Destroy);
    assert_eq!(s.junkyard(Seat::P0), [top]);
    crate::facade::concede(&mut s, &t, &mut Scratch::new(), Seat::P0);
    assert!(s.command_zone().is_empty());
    assert!(s.attraction_deck(Seat::P0).is_empty() && s.junkyard(Seat::P0).is_empty());
    s.check_invariants(&t).unwrap();
}

#[test]
fn a_roll_visits_every_attraction_with_that_number_lit() {
    for (result, expected) in [(1, 0), (2, 2), (6, 2)] {
        let (t, mut s) = game(&[SIX, TWO, BOTH]);
        open_two(&t, &mut s);
        open_two(&t, &mut s);
        let mut sink = Sink::off();
        let visited = visit(&mut Game::new(&mut s, &t, &mut sink), Seat::P0, result).unwrap();
        assert_eq!(visited.len(), expected, "{result}");
        assert_eq!(s.triggers().len(), expected);
        let none = visit(&mut Game::new(&mut s, &t, &mut sink), Seat::P1, result).unwrap();
        assert!(none.is_empty(), "the other player controls none");
    }
}

#[test]
fn a_determinized_game_keeps_the_open_cards_and_deals_the_deck_anew() {
    let (t, mut s) = game(&[SIX, TWO, BOTH, SIX, TWO, BOTH, SIX, TWO]);
    open_two(&t, &mut s);
    let cards = |s: &State<Large>| -> Vec<Option<AttractionPrint>> {
        (s.attraction_deck(Seat::P0).iter())
            .map(|&slot| t.attraction_print::<LargeCardIx>(s.copiable(slot).record(&t).0))
            .collect()
    };
    let sorted = |mut prints: Vec<Option<AttractionPrint>>| {
        prints.sort_unstable();
        prints
    };
    let mut rng = SplitMix64::new(3);
    let mut orders = Vec::new();
    for viewer in [Seat::P0, Seat::P1] {
        for _ in 0..8 {
            let dealt = Observation::new(&s, viewer).determinize(&t, &mut rng);
            assert_eq!(lights(&t, &dealt, Seat::P0), lights(&t, &s, Seat::P0));
            assert_eq!(sorted(cards(&dealt)), sorted(cards(&s)));
            orders.push(cards(&dealt));
        }
    }
    orders.sort_unstable();
    orders.dedup();
    assert!(orders.len() > 1, "no player knows the order");
}

#[test]
fn a_restarted_game_and_a_subgame_shuffle_the_deck_again() {
    let (t, mut s) = game(&[SIX, TWO, BOTH]);
    open_two(&t, &mut s);
    let opened = s.battlefield()[0];
    put(&t, &mut s, opened, Zone::Graveyard, Reason::Destroy);
    let inner = s.deal_subgame(t.format()).unwrap();
    assert_eq!(inner.attraction_deck(Seat::P0).len(), 1);
    assert!(inner.junkyard(Seat::P0).is_empty());
    s.restart(&t, Seat::P1, Bitboard::EMPTY).unwrap();
    assert_eq!(s.attraction_deck(Seat::P0).len(), 3);
    assert!(s.junkyard(Seat::P0).is_empty());
    s.check_invariants(&t).unwrap();
}

#[test]
fn a_question_after_an_opening_keeps_the_opened_attraction_known() {
    let (t, mut s) = game(&[SIX, TWO, BOTH, SIX, TWO, BOTH, SIX, TWO]);
    let top = s.attraction_deck(Seat::P0)[0];
    let spell = give(&t, &mut s, OPEN_AND_ASK.name, Zone::Hand);
    cast_card(&t, &mut s, spell);
    let asked = loop {
        let d = decide(&t, &mut s);
        assert!(!s.stack().is_empty(), "the spell asked its question");
        if d.kind != DecisionKind::Priority {
            break d;
        }
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    };
    s.check_invariants(&t).unwrap();
    let opened = s.definition_name(&t, top);
    let print = |s: &State<Large>| t.attraction_print::<LargeCardIx>(s.copiable(top).record(&t).0);
    let mut rng = SplitMix64::new(3);
    for viewer in [Seat::P0, Seat::P1] {
        for _ in 0..8 {
            let mut dealt = Observation::new(&s, viewer).determinize(&t, &mut rng);
            assert_eq!(dealt.definition_name(&t, top), opened);
            assert_eq!(print(&dealt), print(&s));
            let again = decide(&t, &mut dealt);
            assert_eq!((again.kind, again.len()), (asked.kind, asked.len()));
        }
    }
}

#[test]
fn a_resolution_its_owner_abandons_forgets_the_attraction_it_opened() {
    let supplement = |attractions| Supplement {
        attractions,
        sheets: &[],
    };
    let t = GameTable::with_supplements(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        &[LIBRARY; 3],
        &[],
        &[],
        &[],
        &[supplement(&[]), supplement(&[SIX, TWO])],
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 7, Profile::EXACT).unwrap();
    while decide(&t, &mut s).kind != DecisionKind::Priority {
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    to_main(&mut s);
    let spell = give(&t, &mut s, OPPONENTS_OPEN.name, Zone::Hand);
    cast_card(&t, &mut s, spell);
    while decide(&t, &mut s).kind == DecisionKind::Priority {
        assert!(!s.stack().is_empty(), "the spell asked its question");
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    crate::facade::concede(&mut s, &t, &mut Scratch::new(), Seat::P0);
    s.check_invariants(&t).unwrap();
    assert_eq!(s.attraction_deck(Seat::P1).len(), 2);
    assert_eq!(decide(&t, &mut s).kind, DecisionKind::Priority);
}
