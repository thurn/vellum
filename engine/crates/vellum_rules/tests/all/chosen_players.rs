//! A player a permanent chooses as it enters, and "the chosen player" its other abilities read
//! back (see CR 607.2d): every player for "choose a player", the chooser's opponents for
//! "choose an opponent", and nobody once the chosen player has left the game (CR 800.4a).

use vellum_card::{Amount, ChosenKind, Cost, Effect, Players, Recipients};
use vellum_kernel::chosen::ChosenValue;

use crate::facade::card::{Ability, CardDef, Face, Purpose, Replacement, Types};
use crate::facade::scratch::Scratch;
use crate::facade::state::{Pending, Zone};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, GameTable, Opt, Profile, Replay, Seat, State, apply,
    concede,
};
use vellum_kernel::format::Format;

use super::cast::{cast, index_of};
use super::chosen::{LAND, decide, to_hand};

/// The damage "the chosen player" is dealt by the doll's ability.
static PING_CHOSEN: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::Chosen),
    amount: Amount::Fixed(1),
};

/// "As this artifact enters, choose a player. {0}: This artifact deals 1 damage to the chosen
/// player."
static DOLL: CardDef = CardDef {
    name: "Test Doll",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Player)),
            Ability::activated(Cost::NONE).effect(&PING_CHOSEN),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this artifact enters, choose an opponent. {0}: This artifact deals 1 damage to the
/// chosen player."
static IDOL: CardDef = CardDef {
    name: "Test Idol",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
            Ability::activated(Cost::NONE).effect(&PING_CHOSEN),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&DOLL, &IDOL, &LAND]);

const DECK: &[(u8, &str)] = &[(4, "Test Doll"), (4, "Test Idol"), (32, "Test Plain Land")];

/// A game of `seats` players in the starting player's first main phase, with that player.
fn game(seats: usize) -> (GameTable, State, Seat) {
    let decks = vec![DECK; seats];
    let sideboards: Vec<&[(u8, &str)]> = vec![&[]; seats];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
    super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    (t, s, p)
}

/// Passes priority until a decision other than priority comes or the stack is empty.
fn pass(t: &GameTable, s: &mut State, x: &mut Scratch) -> Decision {
    loop {
        let d = decide(t, s, x, &mut Replay);
        if d.kind != DecisionKind::Priority || s.stack().is_empty() {
            return d;
        }
        apply(s, t, x, &mut Replay, index_of(&d, Opt::Pass).unwrap());
    }
}

/// Casts `slot`, a spell with no cost, and passes until a decision other than priority
/// comes or the stack is empty.
fn cast_and_pass(
    t: &GameTable,
    s: &mut State,
    x: &mut Scratch,
    slot: crate::facade::Slot,
) -> Decision {
    let d = decide(t, s, x, &mut Replay);
    apply(
        s,
        t,
        x,
        &mut Replay,
        index_of(&d, cast(slot)).expect("castable"),
    );
    pass(t, s, x)
}

/// Activates the ping of `slot` and resolves it.
fn ping(t: &GameTable, s: &mut State, x: &mut Scratch, slot: crate::facade::Slot) {
    let d = decide(t, s, x, &mut Replay);
    let activate = (0..d.len() as u16)
        .map(Choice)
        .find(
            |&c| matches!(d.candidates.option(c), Some(Opt::Activate { slot: s, .. }) if s == slot),
        )
        .expect("the ping is offered");
    apply(s, t, x, &mut Replay, activate);
    pass(t, s, x);
}

/// The players a choice of a player offers.
fn offered(d: &Decision) -> Vec<Seat> {
    (0..d.len() as u16)
        .map(|i| match d.candidates.option(Choice(i)) {
            Some(Opt::Player(seat)) => seat,
            other => panic!("{other:?}"),
        })
        .collect()
}

/// "Choose a player" offers every player, the chooser first and then in turn order, and the
/// permanent remembers the one chosen; its "the chosen player" names that player.
#[test]
fn a_permanent_chooses_a_player_and_damages_the_chosen_player() {
    let (t, mut s, p) = game(2);
    let mut x = Scratch::new();
    let doll = to_hand(&t, &mut s, p, "Test Doll");
    let d = cast_and_pass(&t, &mut s, &mut x, doll);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ChoosePlayer, p));
    assert!(matches!(s.pending(), Pending::Resolving(_)));
    let opponent = s.opponents_of(p).in_seat_order().next().unwrap();
    assert_eq!(offered(&d), [p, opponent]);
    let pick = index_of(&d, Opt::Player(opponent)).unwrap();
    apply(&mut s, &t, &mut x, &mut Replay, pick);
    assert_eq!(s.object(doll).zone(), Zone::Battlefield);
    assert_eq!(s.chosen(doll), Some(ChosenValue::Player(opponent)));
    ping(&t, &mut s, &mut x, doll);
    assert_eq!(s.player(opponent).life(), 19);
    assert_eq!(s.player(p).life(), 20);
}

/// In a two-player game "choose an opponent" has one answer, which is taken without asking.
#[test]
fn choosing_an_opponent_asks_nothing_in_a_two_player_game() {
    let (t, mut s, p) = game(2);
    let mut x = Scratch::new();
    let idol = to_hand(&t, &mut s, p, "Test Idol");
    let d = cast_and_pass(&t, &mut s, &mut x, idol);
    assert_ne!(d.prompt.purpose, Purpose::ChoosePlayer);
    assert_eq!(s.object(idol).zone(), Zone::Battlefield);
    let opponent = s.opponents_of(p).in_seat_order().next().unwrap();
    assert_eq!(s.chosen(idol), Some(ChosenValue::Player(opponent)));
}

/// With three players "choose an opponent" offers both opponents, in turn order from the
/// chooser. Once the chosen one has left the game, "the chosen player" is nobody, and the
/// other opponent is not dealt the damage instead.
#[test]
fn a_chosen_opponent_who_left_the_game_is_nobody() {
    let (t, mut s, p) = game(3);
    let mut x = Scratch::new();
    let idol = to_hand(&t, &mut s, p, "Test Idol");
    let d = cast_and_pass(&t, &mut s, &mut x, idol);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ChoosePlayer, p));
    let order: Vec<Seat> = s.players_in_turn_order_from(p, s.opponents_of(p)).collect();
    assert_eq!(order.len(), 2);
    assert_eq!(offered(&d), order);
    let (chosen, other) = (order[1], order[0]);
    apply(
        &mut s,
        &t,
        &mut x,
        &mut Replay,
        index_of(&d, Opt::Player(chosen)).unwrap(),
    );
    assert_eq!(s.chosen_player(idol), Some(chosen));
    ping(&t, &mut s, &mut x, idol);
    assert_eq!(s.player(chosen).life(), 19);
    concede(&mut s, &t, &mut x, chosen);
    assert_eq!(s.chosen_player(idol), None);
    ping(&t, &mut s, &mut x, idol);
    assert_eq!(s.player(other).life(), 20);
    assert_eq!(s.player(p).life(), 20);
}
