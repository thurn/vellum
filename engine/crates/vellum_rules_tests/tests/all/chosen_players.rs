//! A player a permanent chooses as it enters, and "the chosen player" its other abilities read
//! back (see CR 607.2d): every player for "choose a player", the chooser's opponents for
//! "choose an opponent", and nobody once the chosen player has left the game (CR 800.4a).
//! Three seats need the large layout, so every game here is large.

use vellum_card::{
    Amount, ChosenKind, Cost, Effect, Governed, PlayerRules, Players, Recipients, RuleChange, When,
};
use vellum_kernel::chosen::ChosenValue;

use crate::facade::card::{Ability, CardDef, Castings, Face, FaceIx, Purpose, Replacement, Types};
use crate::facade::state::{Pending, TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::zones::drawing;
use crate::facade::{
    CardTable, Choice, DecisionKind, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State,
    Step, apply, concede, next,
};
use vellum_kernel::format::Format;

use super::chosen::LAND;

type Game = State<Large>;
type Slot = <Large as crate::facade::Layout>::Slot;
type Decision = crate::facade::Decision<Large>;

/// The damage "the chosen player" is dealt by the test permanents' ability.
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

/// "As this artifact enters, choose an opponent and a card name. The chosen player reveals each
/// card they draw. {0}: This artifact deals 1 damage to the chosen player."
static SPY: CardDef = CardDef {
    name: "Test Spy",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
            Ability::rule_change(&RuleChange {
                players: Players::Chosen,
                what: Governed::Player(PlayerRules::DRAWS_REVEALED),
                when: When::AsUsual,
            }),
            Ability::activated(Cost::NONE).effect(&PING_CHOSEN),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&DOLL, &IDOL, &SPY, &LAND]);

const DECK: &[(u8, &str)] = &[
    (4, "Test Doll"),
    (4, "Test Idol"),
    (4, "Test Spy"),
    (28, "Test Plain Land"),
];

/// A game of `seats` players at P0's first precombat main phase, with P0.
fn game(seats: usize) -> (GameTable, Game, Seat) {
    let decks = vec![DECK; seats];
    let sideboards: Vec<&[(u8, &str)]> = vec![&[]; seats];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = Game::deal(&t, 5, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    (t, s, Seat::P0)
}

/// Moves a copy of `name` from `player`'s library to their hand.
fn to_hand(t: &GameTable, s: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = (crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library))))
        .find(|&slot| s.definition_name(t, slot) == name)
        .unwrap();
    s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        Zone::Hand,
        Place::Top,
    )
    .unwrap();
    slot
}

fn decide(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>) -> Decision {
    match next(s, t, x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

fn index_of(d: &Decision, opt: Opt<Large>) -> Option<Choice> {
    (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| d.candidates.option(c) == Some(opt))
}

/// Passes priority until a decision other than priority comes or the stack is empty.
fn pass(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>) -> Decision {
    loop {
        let d = decide(t, s, x);
        if d.kind != DecisionKind::Priority || s.stack().is_empty() {
            return d;
        }
        apply(s, t, x, &mut Replay, index_of(&d, Opt::Pass).unwrap());
    }
}

/// Casts `slot`, a spell with no cost, and passes until a decision other than priority comes
/// or the stack is empty.
fn cast_and_pass(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, slot: Slot) -> Decision {
    let d = decide(t, s, x);
    let cast = Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    apply(s, t, x, &mut Replay, index_of(&d, cast).expect("castable"));
    pass(t, s, x)
}

/// Activates the ping of `slot` and resolves it.
fn ping(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, slot: Slot) {
    let d = decide(t, s, x);
    let activate = (0..d.len() as u16)
        .map(Choice)
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot: on, .. }) if on == slot)
        })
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
    let mut x = Scratch::recording();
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
    let mut x = Scratch::recording();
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
    let mut x = Scratch::recording();
    let idol = to_hand(&t, &mut s, p, "Test Idol");
    let d = cast_and_pass(&t, &mut s, &mut x, idol);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ChoosePlayer, p));
    let order: Vec<Seat> = s.players_in_turn_order_from(p, s.opponents_of(p)).collect();
    assert_eq!(order.len(), 2);
    assert_eq!(offered(&d), order);
    let (chosen, other) = (order[1], order[0]);
    let pick = index_of(&d, Opt::Player(chosen)).unwrap();
    apply(&mut s, &t, &mut x, &mut Replay, pick);
    assert_eq!(s.chosen_player(idol), Some(chosen));
    ping(&t, &mut s, &mut x, idol);
    assert_eq!(s.player(chosen).life(), 19);
    concede(&mut s, &t, &mut x, chosen);
    ping(&t, &mut s, &mut x, idol);
    assert!(!s.players().contains(chosen));
    assert_eq!(s.chosen_player(idol), None);
    assert_eq!(s.player(other).life(), 20);
    assert_eq!(s.player(p).life(), 20);
}

/// Casts Test Spy with three players and chooses the second opponent, then the first name.
fn spy(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, p: Seat) -> (Slot, Seat, Seat) {
    let spy = to_hand(t, s, p, "Test Spy");
    let d = cast_and_pass(t, s, x, spy);
    assert_eq!(d.prompt.purpose, Purpose::ChoosePlayer);
    let order = offered(&d);
    apply(
        s,
        t,
        x,
        &mut Replay,
        index_of(&d, Opt::Player(order[1])).unwrap(),
    );
    let d = decide(t, s, x);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::CardName, p));
    apply(s, t, x, &mut Replay, Choice(0));
    (spy, order[1], order[0])
}

/// A permanent that chooses a player and a card name as it enters is asked both in that order,
/// and each reader finds the value of the kind it names.
#[test]
fn a_permanent_remembers_a_chosen_player_and_a_chosen_name() {
    let (t, mut s, p) = game(3);
    let mut x = Scratch::recording();
    let (spy, chosen, other) = spy(&t, &mut s, &mut x, p);
    assert_eq!(s.chosen_player(spy), Some(chosen));
    let name = s.chosen_of(spy, ChosenKind::CardName).expect("a card name");
    assert!(name.card_name(&t).is_some());
    let both: Vec<_> = s.all_chosen(spy).collect();
    assert_eq!(both, [ChosenValue::Player(chosen), name]);
    assert_eq!(s.chosen_of(spy, ChosenKind::Color), None);
    ping(&t, &mut s, &mut x, spy);
    assert_eq!((s.player(chosen).life(), s.player(other).life()), (19, 20));
}

/// "The chosen player reveals each card they draw": every player knows each card of one
/// instruction, and nobody else's draws are shown.
#[test]
fn a_chosen_player_reveals_each_card_they_draw() {
    let (t, mut s, p) = game(3);
    let mut x = Scratch::recording();
    let (_, chosen, other) = spy(&t, &mut s, &mut x, p);
    for (player, shown) in [(chosen, true), (other, false)] {
        let before: Vec<Slot> =
            crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Hand))).collect();
        drawing::draw(
            &mut crate::facade::game::Game::new(&mut s, &t, &mut x.events),
            player,
            2,
        )
        .unwrap();
        let drawn: Vec<Slot> = crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Hand)))
            .filter(|slot| !before.contains(slot))
            .collect();
        assert_eq!(drawn.len(), 2);
        for slot in drawn {
            assert_eq!(s.knows(p, slot), shown);
            assert!(s.knows(player, slot));
        }
    }
}
