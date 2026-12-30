//! "One or more permanents enter" abilities that act on every permanent that entered: each token
//! of a stack, those that have left since, and the copies they make, which enter together.

use super::*;
use vellum_card::effect::build::create_copies_arriving;
use vellum_card::{Arrival, PaidAmount, Replacement, Rewrite};
use vellum_kernel::bitboard::Bitboard;
use vellum_kernel::event::Sink;
use vellum_rules::replacement::event::{self, Entry, Reason};

const THEIR_TOKENS: Filter = Filter::All(&[Filter::Token, Filter::Whose(&Players::EachOpponent)]);
const YOUR_TOKENS: Filter = Filter::All(&[Filter::Token, Filter::Whose(&Players::You)]);
const YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

/// "Whenever one or more tokens your opponents control enter, for each of them, create a tapped
/// token that's a copy of it. This ability triggers only once each turn."
const COPIES_THEM: Ability =
    Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::A(THEIR_TOKENS)).batched())
        .effect(&create_copies_arriving(
            Players::You,
            Objects::Carried,
            Amount::Fixed(1),
            None,
            &Arrival::TAPPED,
        ))
        .triggers_once_each_turn();

/// It gains 1 life for each event that puts tokens onto the battlefield under its controller's
/// control.
static COPIER: CardDef = creature_card!(
    "Test Copier",
    &[
        COPIES_THEM,
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::A(YOUR_TOKENS)).batched())
            .effect(&gain_life(you(), 1)),
    ]
)
.creating(&[&SOLDIER_TOKEN, &MONK_TOKEN]);
static ADDS_A_MONK: CardDef = ench_card!(
    "Test Monk Adder",
    &[Ability::replacing(&Replacement::plus_token(
        Players::You,
        &MONK_TOKEN
    ))]
);
static DOUBLER: CardDef = ench_card!(
    "Test Doubler",
    &[Ability::replacing(&Replacement::tokens_created(
        Players::You,
        Rewrite::Multiply(2)
    ))]
);
/// "Whenever one or more creatures you control enter, if no mana was spent to cast them, you gain 1
/// life."
static FREE_WATCHER: CardDef =
    ench_card!(
        "Test Free Watcher",
        &[Ability::triggered(
            &Trigger::of(TriggerEvent::Enters, Subject::A(YOUR_CREATURES)).batched()
        )
        .only_if(&Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpentOnEntrants),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&gain_life(you(), 1))]
    );
static BODY: CardDef = creature_card!("Test Body", &[]);

static ENTRANT_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &COPIER,
    &ADDS_A_MONK,
    &DOUBLER,
    &FREE_WATCHER,
    &BODY,
    &SOLDIER_TOKEN,
    &MONK_TOKEN,
]);
const ENTRANT_DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Copier"),
    (4, "Test Monk Adder"),
    (4, "Test Doubler"),
    (4, "Test Free Watcher"),
    (4, "Test Body"),
];

fn entrant_game(seats: usize) -> (GameTable, State<Large>) {
    let decks = vec![ENTRANT_DECK; seats];
    let sideboards: Vec<&Decklist> = vec![&[]; seats];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &ENTRANT_CARDS, &decks, &sideboards).unwrap();
    let s = State::deal(&t, 7, Profile::EXACT).unwrap();
    (t, s)
}

/// Plays on to the first main phase, so that the turn has begun and the layer results know the
/// permanents the test put onto the battlefield.
fn begin(t: &GameTable, s: &mut State<Large>) {
    let mut x = Scratch::new();
    loop {
        let Step::Decide(_) = next(s, t, &mut x, &mut Replay) else {
            panic!("the game ended before its first main phase");
        };
        if s.turn().step() == TurnStep::PrecombatMain {
            return;
        }
        apply(s, t, &mut x, &mut Replay, Choice(0));
    }
}

/// How many tokens named `name` this player controls.
fn tokens_of(t: &GameTable, s: &State<Large>, player: Seat, name: &str) -> u64 {
    s.battlefield()
        .iter()
        .filter(|&&slot| s.controller(slot) == player)
        .filter(|&&slot| t.def(s.definition(slot).record(t).0).name == name)
        .map(|&slot| s.multiplicity(slot))
        .sum()
}

/// Has every soldier token leave the battlefield at once.
fn wipe_soldiers(t: &GameTable, s: &mut State<Large>) {
    let mut soldiers = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if t.def(s.definition(slot).record(t).0).name == SOLDIER_TOKEN.name {
            soldiers.insert(slot);
        }
    }
    let (sink, entry) = (&mut Sink::off(), Entry::default());
    event::move_batch(
        s,
        t,
        sink,
        soldiers,
        Zone::Graveyard,
        Reason::Destroy,
        entry,
    )
    .unwrap();
}

/// A stack of five tokens is five tokens to each of two abilities under different players, even
/// when all five have died before either resolves.
#[test]
fn each_ability_copies_every_token_of_a_stack_that_has_died() {
    for dies in [false, true] {
        let (t, mut s) = entrant_game(3);
        put_card(&t, &mut s, Seat::P0, &COPIER, Zone::Battlefield);
        put_card(&t, &mut s, Seat::P2, &COPIER, Zone::Battlefield);
        begin(&t, &mut s);
        create_tokens_via_rules(&t, &mut s, Seat::P1, &SOLDIER_TOKEN, 5);
        assert_eq!(s.triggers().len(), 2);
        // The effect that created them still finds them all in the slot it made.
        assert_eq!(slots_by_name(&t, &s, SOLDIER_TOKEN.name), 1);
        s.check_invariants(&t).unwrap();
        if dies {
            wipe_soldiers(&t, &mut s);
        }
        // The first copies made are tokens of an opponent for the other Copier, which has triggered
        // this turn already.
        resolve_stack(&t, &mut s);
        for player in [Seat::P0, Seat::P2] {
            assert_eq!(tokens_of(&t, &s, player, SOLDIER_TOKEN.name), 5, "{dies}");
        }
        s.check_invariants(&t).unwrap();
    }
}

/// More tokens than a game has slots are carried and copied as a stack, though one of them has
/// died by itself.
#[test]
fn a_huge_stack_is_copied_whole() {
    let (t, mut s) = entrant_game(2);
    put_card(&t, &mut s, Seat::P0, &COPIER, Zone::Battlefield);
    begin(&t, &mut s);
    create_tokens_via_rules(&t, &mut s, Seat::P1, &SOLDIER_TOKEN, 100_000);
    let stack = (s.battlefield().iter().copied())
        .find(|&slot| s.multiplicity(slot) > 1)
        .unwrap();
    let sink = &mut Sink::off();
    let one = s.split_token_stack(sink, stack, 1).unwrap();
    event::move_one(&mut s, &t, sink, one, Zone::Graveyard, Reason::Destroy).unwrap();
    resolve_stack(&t, &mut s);
    assert_eq!(tokens_of(&t, &s, Seat::P1, SOLDIER_TOKEN.name), 99_999);
    assert_eq!(tokens_of(&t, &s, Seat::P0, SOLDIER_TOKEN.name), 100_000);
}

/// Replacement effects apply once to all the copies one ability makes, of whichever kinds
/// ([CR 614.5](https://yawgatog.com/resources/magic-rules/#R6145)): one Monk is added
/// for all of them.
#[test]
fn copies_of_two_kinds_are_one_event() {
    let (t, mut s) = entrant_game(2);
    put_card(&t, &mut s, Seat::P0, &COPIER, Zone::Battlefield);
    put_card(&t, &mut s, Seat::P0, &ADDS_A_MONK, Zone::Battlefield);
    put_card(&t, &mut s, Seat::P1, &ADDS_A_MONK, Zone::Battlefield);
    begin(&t, &mut s);
    create_tokens_via_rules(&t, &mut s, Seat::P1, &SOLDIER_TOKEN, 2);
    resolve_stack(&t, &mut s);
    assert_eq!(tokens_of(&t, &s, Seat::P0, SOLDIER_TOKEN.name), 2);
    // A copy of theirs, and the one added to all three copies.
    assert_eq!(tokens_of(&t, &s, Seat::P0, MONK_TOKEN.name), 2);
    assert_eq!(s.player(Seat::P0).life(), 21, "the copies entered together");
}

#[test]
fn a_doubler_doubles_every_kind_of_copy() {
    let (t, mut s) = entrant_game(2);
    put_card(&t, &mut s, Seat::P0, &COPIER, Zone::Battlefield);
    put_card(&t, &mut s, Seat::P0, &DOUBLER, Zone::Battlefield);
    put_card(&t, &mut s, Seat::P1, &ADDS_A_MONK, Zone::Battlefield);
    begin(&t, &mut s);
    create_tokens_via_rules(&t, &mut s, Seat::P1, &SOLDIER_TOKEN, 2);
    resolve_stack(&t, &mut s);
    assert_eq!(tokens_of(&t, &s, Seat::P0, SOLDIER_TOKEN.name), 4);
    assert_eq!(tokens_of(&t, &s, Seat::P0, MONK_TOKEN.name), 2);
    assert_eq!(s.player(Seat::P0).life(), 21);
}

/// Mana spent on the creatures that entered stops the ability, and none spent lets it trigger.
#[test]
fn mana_spent_on_entrants_is_read_as_they_enter() {
    for (mana_spent, life) in [(0, 21), (2, 20)] {
        let (t, mut s) = entrant_game(2);
        put_card(&t, &mut s, Seat::P0, &FREE_WATCHER, Zone::Battlefield);
        let mut bodies = Bitboard::EMPTY;
        for _ in 0..2 {
            bodies.insert(put_card(&t, &mut s, Seat::P0, &BODY, Zone::Exile));
        }
        let entry = Entry {
            mana_spent,
            ..Entry::default()
        };
        let sink = &mut Sink::off();
        event::move_batch(
            &mut s,
            &t,
            sink,
            bodies,
            Zone::Battlefield,
            Reason::Effect,
            entry,
        )
        .unwrap();
        resolve_stack(&t, &mut s);
        assert_eq!(s.player(Seat::P0).life(), life);
    }
}
