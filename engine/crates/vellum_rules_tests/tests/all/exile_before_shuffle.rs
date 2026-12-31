//! Cards drafted and left out of the deck, which a player exiles before the game for a card of their
//! deck such as Arcane Savant ([`vellum_card::Drafting::ExileBeforeShuffle`]): who is asked, what
//! they may choose, and what the linked ability finds ([`Filter::ExiledWithCardsNamed`]).

use super::LAND;
use crate::Other as _;
use crate::facade::card::{Ability, CardDef, Face, Keywords, Purpose, Types, mana};
use crate::facade::ids::{LargeCardIx, LargeSlot, Seat, SlotId as _};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decklist, GameTable, Large, Profile, Replay, Scratch, Small, Step, apply,
    concede, next,
};
use vellum_card::{DraftNotes, Drafting, Filter};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::format::Format;

/// The layout with room for every table size.
type State = crate::facade::State<Large>;
type Decision = crate::facade::Decision<Large>;
type Opt = crate::facade::Opt<Large>;

const VANILLA: Face = Face {
    cost: mana("{1}{W}"),
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};

const fn card(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}

/// Exiles one instant or sorcery card.
static SAVANT: CardDef = card(
    "Test Savant",
    &[Face {
        abilities: &[Ability::drafting(&Drafting::ExileBeforeShuffle {
            cards: Types::INSTANT.union(Types::SORCERY),
            least: 1,
            or_more: false,
        })],
        ..VANILLA
    }],
);
/// Exiles three or more creature cards.
static CHIMERA: CardDef = card(
    "Test Chimera",
    &[Face {
        abilities: &[Ability::drafting(&Drafting::ExileBeforeShuffle {
            cards: Types::CREATURE,
            least: 3,
            or_more: true,
        })],
        ..VANILLA
    }],
);
static BEAR: CardDef = card("Test Bear", &[VANILLA]);
static ELF: CardDef = card("Test Elf", &[VANILLA]);
static BIRD: CardDef = card(
    "Test Bird",
    &[Face {
        keywords: Keywords::FLYING,
        ..VANILLA
    }],
);
static BOLT: CardDef = card(
    "Test Bolt",
    &[Face {
        types: Types::INSTANT,
        power: None,
        toughness: None,
        ..VANILLA
    }],
);
static RITE: CardDef = card(
    "Test Rite",
    &[Face {
        types: Types::SORCERY,
        power: None,
        toughness: None,
        ..VANILLA
    }],
);

/// "{0}: Restart the game."
static RESTARTER: CardDef = card(
    "Test Restarter",
    &[Face {
        abilities: &[Ability::activated(vellum_card::Cost::NONE)
            .effect(&vellum_card::prelude::restart_game(Filter::Any))],
        ..VANILLA
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &RESTARTER, &SAVANT, &CHIMERA, &BEAR, &ELF, &BIRD, &BOLT, &RITE,
]);

const LANDS: &Decklist = &[(40, "Test Land")];
const ONE_SAVANT: &Decklist = &[(39, "Test Land"), (1, "Test Savant")];
const TWO_SAVANTS: &Decklist = &[(38, "Test Land"), (2, "Test Savant")];
const ONE_CHIMERA: &Decklist = &[(39, "Test Land"), (1, "Test Chimera")];
const TWO_CHIMERAS: &Decklist = &[(38, "Test Land"), (2, "Test Chimera")];
const SPELLS: &Decklist = &[(1, "Test Bolt"), (1, "Test Rite"), (1, "Test Bear")];

/// What a player who drafted noted: a record that says nothing else still says that they drafted.
const DRAFTED: &[DraftNotes] = &[DraftNotes {
    card: "Test Savant",
    ..DraftNotes::NONE
}];

/// A game of these decks and sideboards, whose players drafted where `drafted` says so.
fn table(decks: &[&Decklist], sideboards: &[&Decklist], drafted: &[bool]) -> GameTable {
    let mut t = GameTable::for_seats(Format::constructed(), &CARDS, decks, sideboards).unwrap();
    for (seat, _) in (Seat::ALL.into_iter().zip(drafted)).filter(|&(_, &drafted)| drafted) {
        t.note_draft(seat, DRAFTED, &CARDS).unwrap();
    }
    t
}

/// A question asked before the opening hands: whether to reveal, or what may be exiled.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Asked {
    Reveal,
    Exile {
        cards: Vec<&'static str>,
        done: bool,
    },
}

/// Plays the start of a game up to the first mulligan question, with the player who may go first
/// going first. Each question about drafted cards is answered by the next of `answers`: yes or no
/// by "yes" and "no", a card by its name, and enough cards by "done".
fn start(t: &GameTable, answers: &[&str]) -> (State, Vec<(Seat, Asked)>) {
    let mut s = State::deal(t, 5, Profile::EXACT).unwrap();
    let mut asked = Vec::new();
    let mut answers = answers.iter();
    loop {
        let d = decide(t, &mut s);
        let choice = match d.prompt.purpose {
            Purpose::PlayOrDraw => Choice(0),
            Purpose::Mulligan => break,
            Purpose::May | Purpose::Wish => {
                asked.push((d.player, question(t, &d)));
                let answer = *answers.next().unwrap_or_else(|| panic!("asked {asked:?}"));
                (0..d.len())
                    .map(|at| Choice(at as u16))
                    .find(|&c| said(t, &d, c) == answer)
                    .unwrap_or_else(|| panic!("{answer} is not offered in {asked:?}"))
            }
            purpose => panic!("asked {purpose:?}"),
        };
        apply(&mut s, t, &mut Scratch::new(), &mut Replay, choice);
        s.check_invariants(t).unwrap();
    }
    assert_eq!(answers.next(), None, "every answer was asked for");
    (s, asked)
}

fn said(t: &GameTable, d: &Decision, c: Choice) -> &'static str {
    match d.candidates.option(c) {
        Some(Opt::Yes) => "yes",
        Some(Opt::No) => "no",
        Some(Opt::Done) => "done",
        Some(Opt::Number(index)) => {
            let card = t
                .sideboard_card::<LargeCardIx>(d.player, index.to_u8_saturating())
                .unwrap();
            t.def(card).name
        }
        other => panic!("offers {other:?}"),
    }
}

fn question(t: &GameTable, d: &Decision) -> Asked {
    let mut cards: Vec<_> = (0..d.len())
        .map(|at| said(t, d, Choice(at as u16)))
        .collect();
    if cards == ["yes", "no"] {
        return Asked::Reveal;
    }
    let every = cards.len();
    cards.retain(|&card| card != "done");
    Asked::Exile {
        done: cards.len() < every,
        cards,
    }
}

/// The next question of the game.
fn decide(t: &GameTable, s: &mut State) -> Decision {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
    }
}

/// The names of the cards in exile that `you` exiled with cards named `name`, sorted.
fn exiled_with(t: &GameTable, s: &State, you: Seat, name: &'static str) -> Vec<&'static str> {
    use crate::facade::filter::Evaluate as _;
    let filter = Filter::ExiledWithCardsNamed(name);
    let mut found: Vec<_> = super::fixture_slots(s.in_zone(Zone::Exile))
        .filter(|&slot| filter.matches(s, t, slot, you, &vellum_card::Words::NONE))
        .map(|slot| s.definition_name(t, slot))
        .collect();
    found.sort_unstable();
    found
}

fn first(s: &State) -> Seat {
    s.turn().starting_player()
}

#[test]
fn a_player_who_drafted_reveals_a_card_and_exiles_one_of_the_offered_kind() {
    let t = table(&[ONE_SAVANT, ONE_SAVANT], &[SPELLS, SPELLS], &[true, true]);
    let (s, asked) = start(&t, &["yes", "Test Rite", "no"]);
    let me = first(&s);
    let choice = Asked::Exile {
        cards: vec!["Test Bolt", "Test Rite"],
        done: false,
    };
    assert_eq!(
        asked,
        [
            (me, Asked::Reveal),
            (me, choice),
            (me.other(), Asked::Reveal)
        ]
    );
    assert_eq!(exiled_with(&t, &s, me, SAVANT.name), ["Test Rite"]);
    assert_eq!(exiled_with(&t, &s, me, CHIMERA.name), [""; 0]);
    assert_eq!(exiled_with(&t, &s, me.other(), SAVANT.name), [""; 0]);
    let rite: LargeSlot = s.in_zone(Zone::Exile).sole().unwrap();
    assert_eq!(s.object(rite).owner(), Some(me));
    // The card stays in the deck, and after the shuffle nobody knows where.
    let cards = s.library(me).len() + s.hand_size(me) as usize;
    assert_eq!(cards, 40);
    for &slot in s.library(me) {
        assert!(!s.knows(me, slot) && !s.knows(me.other(), slot));
    }
    assert_eq!(s.zone(ZoneKey::Of(me, Zone::Hand)).count(), 7);
}

#[test]
fn a_player_with_no_drafted_card_to_exile_is_asked_nothing() {
    // No draft, whatever the sideboard holds.
    let no_draft = table(&[ONE_SAVANT, ONE_SAVANT], &[SPELLS, SPELLS], &[false; 2]);
    // Drafted, with an empty sideboard and with no instant or sorcery card in it.
    let no_cards = table(
        &[ONE_SAVANT, ONE_SAVANT],
        &[&[], &[(3, "Test Bear")]],
        &[true, true],
    );
    // Too few creature cards for a Chimera.
    let two_left = table(
        &[ONE_CHIMERA, LANDS],
        &[&[(2, "Test Bear")], &[]],
        &[true; 2],
    );
    // No card that asks in the deck.
    let no_exiler = table(&[LANDS, LANDS], &[SPELLS, SPELLS], &[true, true]);
    let asks_nothing = |t: &GameTable| {
        let (s, asked) = start(t, &[]);
        assert_eq!(asked, []);
        assert!(s.in_zone(Zone::Exile).is_empty());
    };
    asks_nothing(&no_draft);
    asks_nothing(&no_cards);
    asks_nothing(&two_left);
    asks_nothing(&no_exiler);
}

#[test]
fn each_further_copy_is_asked_about_while_a_card_is_left() {
    let decks: &[&Decklist] = &[TWO_SAVANTS, TWO_SAVANTS];
    let t = table(decks, &[SPELLS, SPELLS], &[true, true]);
    // The second copy has one card left, which is no choice. Declining one copy declines both.
    let (s, asked) = start(&t, &["yes", "Test Bolt", "yes", "no"]);
    let me = first(&s);
    assert_eq!(asked.len(), 4);
    assert_eq!(asked[2], (me, Asked::Reveal));
    assert_eq!(asked[3], (me.other(), Asked::Reveal));
    assert_eq!(
        exiled_with(&t, &s, me, SAVANT.name),
        ["Test Bolt", "Test Rite"]
    );

    // With one card, the second copy has none left.
    let one: &Decklist = &[(1, "Test Bolt")];
    let t = table(decks, &[one, one], &[true, true]);
    let (s, asked) = start(&t, &["yes", "yes"]);
    assert_eq!(asked.len(), 2);
    assert_eq!(s.in_zone(Zone::Exile).count(), 2);
}

#[test]
fn three_or_more_cards_are_exiled_with_no_maximum() {
    let five: &Decklist = &[(3, "Test Bear"), (1, "Test Elf"), (1, "Test Bird")];
    let t = table(&[ONE_CHIMERA, ONE_CHIMERA], &[five, five], &[true, true]);
    let picks = ["Test Bear", "Test Elf", "Test Bird"];
    let answers = [
        &["yes"][..],
        &picks,
        &["done", "yes"],
        &picks,
        &["Test Bear"; 2],
    ]
    .concat();
    let (s, asked) = start(&t, &answers);
    let me = first(&s);
    let offers: Vec<_> = (asked.iter())
        .filter_map(|(player, asked)| match asked {
            Asked::Exile { cards, done } if *player == me => Some((cards.len(), *done)),
            _ => None,
        })
        .collect();
    assert_eq!(offers, [(5, false), (4, false), (3, false), (2, true)]);
    assert_eq!(exiled_with(&t, &s, me, CHIMERA.name).len(), 3);
    // Once every card is chosen there is nothing more to ask.
    assert_eq!(exiled_with(&t, &s, me.other(), CHIMERA.name).len(), 5);
}

#[test]
fn a_second_copy_needs_three_more_cards() {
    let six: &Decklist = &[(6, "Test Bear")];
    let t = table(&[TWO_CHIMERAS, LANDS], &[six, &[]], &[true, false]);
    let bears = ["Test Bear"; 3];
    // Three each: the second copy takes all that are left.
    let (s, asked) = start(&t, &[&["yes"][..], &bears, &["done", "yes"]].concat());
    assert_eq!(asked.last(), Some(&(Seat::P0, Asked::Reveal)));
    assert_eq!(exiled_with(&t, &s, Seat::P0, CHIMERA.name).len(), 6);
    // Four for the first leave two, which is too few for the second.
    let (s, _) = start(&t, &[&["yes"][..], &bears, &["Test Bear", "done"]].concat());
    assert_eq!(exiled_with(&t, &s, Seat::P0, CHIMERA.name).len(), 4);
}

#[test]
fn four_players_are_asked_in_turn_order() {
    let t = table(&[ONE_SAVANT; 4], &[SPELLS; 4], &[true, true, false, true]);
    let (s, asked) = start(
        &t,
        &["yes", "Test Bolt", "yes", "Test Bolt", "yes", "Test Rite"],
    );
    let order: Vec<Seat> = (s.players_in_turn_order_from(first(&s), s.players()))
        .filter(|&p| p != Seat::ALL[2])
        .collect();
    let players: Vec<Seat> = (asked.iter())
        .filter(|(_, asked)| *asked == Asked::Reveal)
        .map(|&(player, _)| player)
        .collect();
    assert_eq!(players, order);
    for player in order {
        assert_eq!(exiled_with(&t, &s, player, SAVANT.name).len(), 1);
    }
}

#[test]
fn a_card_that_leaves_exile_is_no_longer_among_those_exiled() {
    let t = table(&[ONE_SAVANT, LANDS], &[SPELLS, &[]], &[true, false]);
    let (mut s, _) = start(&t, &["yes", "Test Bolt"]);
    let bolt = s.in_zone(Zone::Exile).sole().unwrap();
    for zone in [Zone::Hand, Zone::Exile] {
        s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            bolt,
            zone,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
        assert_eq!(exiled_with(&t, &s, Seat::P0, SAVANT.name), [""; 0]);
    }
}

/// The first question about drafted cards of a new game of `t`.
fn to_first_question(t: &GameTable) -> (State, Decision) {
    let mut s = State::deal(t, 5, Profile::EXACT).unwrap();
    loop {
        let d = decide(t, &mut s);
        if d.prompt.purpose != Purpose::PlayOrDraw {
            return (s, d);
        }
        apply(&mut s, t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
}

#[test]
fn a_player_who_leaves_declines_and_the_next_player_is_asked() {
    let t = table(&[ONE_SAVANT; 3], &[SPELLS; 3], &[true; 3]);
    for reveals in [false, true] {
        let (mut s, d) = to_first_question(&t);
        assert_eq!(d.prompt.purpose, Purpose::May);
        if reveals {
            apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
            assert_eq!(decide(&t, &mut s).prompt.purpose, Purpose::Wish);
        }
        concede(&mut s, &t, &mut Scratch::new(), d.player);
        s.check_invariants(&t).unwrap();
        let asked = decide(&t, &mut s);
        assert_eq!(asked.prompt.purpose, Purpose::May);
        assert_eq!(asked.player, s.next_player(d.player));
        assert!(s.in_zone(Zone::Exile).is_empty());
    }
}

#[test]
fn a_question_and_the_cards_exiled_survive_a_change_of_layout() {
    let t = table(&[TWO_SAVANTS, LANDS], &[SPELLS, &[]], &[true, false]);
    let mut small = crate::facade::State::<Small>::new(&t, 5, Profile::EXACT).unwrap();
    // Who plays first, whether to reveal, and the first card on offer.
    for purpose in [Purpose::PlayOrDraw, Purpose::May, Purpose::Wish] {
        assert_eq!(crate::decide(&t, &mut small).prompt.purpose, purpose);
        apply(&mut small, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    // One card is exiled, and the second copy is asked about.
    let mut s = small.widen();
    let d = decide(&t, &mut s);
    assert_eq!((d.player, d.prompt.purpose), (Seat::P0, Purpose::May));
    assert_eq!(exiled_with(&t, &s, Seat::P0, SAVANT.name), ["Test Bolt"]);
    apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    let both = ["Test Bolt", "Test Rite"];
    assert_eq!(exiled_with(&t, &s, Seat::P0, SAVANT.name), both);
}

/// A restarted game follows the procedures that start any game (see CR 728.1), so its players may
/// exile the drafted cards that are still outside it. The cards exiled before are in the decks.
#[test]
fn a_restarted_game_asks_again() {
    let deck: &Decklist = &[(38, "Test Land"), (1, "Test Savant"), (1, "Test Restarter")];
    let t = table(&[deck, deck], &[SPELLS, SPELLS], &[true, true]);
    let (mut s, _) = start(&t, &["yes", "Test Bolt", "no"]);
    let me = first(&s);
    let restarter = LargeSlot::all()
        .find(|&slot| {
            s.object(slot).owner() == Some(me) && s.definition_name(&t, slot) == RESTARTER.name
        })
        .unwrap();
    s.board().place(restarter, Zone::Battlefield).unwrap();
    let mut asked = None;
    for _ in 0..40 {
        let d = decide(&t, &mut s);
        if d.prompt.purpose == Purpose::May {
            asked = Some(d.player);
            break;
        }
        let activate = (0..d.len())
            .map(|at| Choice(at as u16))
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Activate { .. })));
        let c = activate
            .filter(|_| s.stack().is_empty())
            .unwrap_or(Choice(0));
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, c);
    }
    assert!(s.restarted());
    assert_eq!(asked, Some(first(&s)));
    // The card exiled before is in the deck now, so only the other one is left to exile.
    apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    assert_eq!(exiled_with(&t, &s, me, SAVANT.name), ["Test Rite"]);
    s.check_invariants(&t).unwrap();
}
