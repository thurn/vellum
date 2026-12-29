//! "[Player] faces a villainous choice — [one], or [other]" ([`villainous_choice`], see
//! CR 701.55a), and "choose one at random. If [condition], you choose one instead."
//! ([`ExtraModes::choose_instead`]).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

/// "They sacrifice a creature of their choice, or they lose 2 life and you gain 5 life."
const OPTIONS: &[Effect; 2] = &[
    sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
    sequence(&[lose_life(target_player(), 2), gain_life(you(), 5)]),
];
static FACE_IT: Effect = villainous_choice(target_player(), OPTIONS);

/// "Target player faces a villainous choice."
static SCHEME: CardDef = card(
    "Test Scheme",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&FACE_IT)])],
);
/// "When this creature dies, each opponent faces a villainous choice."
static PLOTTER: CardDef = card(
    "Test Plotter",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(
            &[Ability::triggered(&Trigger::DIES).effect(&for_each_player(
                each_opponent(),
                &villainous_choice(
                    that_player(),
                    &[
                        sacrifice_chosen(that_player(), Filter::Types(Types::CREATURE), 1),
                        sequence(&[lose_life(that_player(), 2), gain_life(you(), 5)]),
                    ],
                ),
            ))],
        )],
);
/// "If an opponent would face a villainous choice, they face that choice an additional time."
static ENCORE: CardDef = card(
    "Test Encore",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(
            &Replacement::faces_villainous_choice_again(Players::EachOpponent),
        )])],
);
/// "Discard a card."
static DISCARD: CardDef = card(
    "Test Discard",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&discard(you(), 1))])],
);
const THREE: &[Mode] = &[
    Mode::new(&gain_life(you(), 1), &[]),
    Mode::new(&gain_life(you(), 10), &[]),
    Mode::new(&gain_life(you(), 100), &[]),
];
static IF_DISCARDED: ExtraModes = ExtraModes::choose_instead(Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
));
static ONE_OF_THREE: Modal = Modal::choose_one_at_random(THREE).with_extra(&IF_DISCARDED);
/// "When this creature enters, choose one at random. If you discarded a card this turn, you choose
/// one instead. • You gain 1 life. • You gain 10 life. • You gain 100 life."
static FRACTURED: CardDef = card(
    "Test Fractured",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&ONE_OF_THREE)])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &SCHEME, &PLOTTER, &ENCORE, &DISCARD, &FRACTURED]);
const DECK: &[(u8, &str)] = &[
    (26, LAND.name),
    (4, SCHEME.name),
    (4, PLOTTER.name),
    (4, ENCORE.name),
    (4, DISCARD.name),
    (4, FRACTURED.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn lives(g: &Game) -> [i64; 2] {
    [g.me, g.them].map(|player| i64::from(g.s.player(player).life()))
}

/// `player` casts `name` and nothing has resolved yet.
fn casts(g: &mut Game, player: Seat, name: &str) {
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
}

/// `player` is asked the villainous choice, with both options offered, and picks one.
fn faces(g: &mut Game, player: Seat, option: u8) {
    let question = g.current();
    assert_eq!(question.prompt.purpose, Purpose::OneOf);
    assert_eq!((question.player, question.len()), (player, 2));
    g.pick(Opt::Number(option));
}

/// Two choices faced in turn: the first takes the player's only creature, so the second is one
/// they can't carry out and may choose all the same (see CR 701.55b).
#[test]
fn an_option_that_cannot_be_done_may_be_chosen_and_does_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let creature = g.give(them, FRACTURED.name, Zone::Battlefield);
    for _ in 0..2 {
        casts(&mut g, me, SCHEME.name);
        g.pick(Opt::Player(them));
    }
    for _ in 0..2 {
        g.pass_both();
        faces(&mut g, them, 0);
        assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
        assert_eq!(lives(&g), [20, 20]);
    }
    casts(&mut g, me, SCHEME.name);
    g.pick(Opt::Player(them));
    g.pass_both();
    faces(&mut g, them, 1);
    assert_eq!(lives(&g), [25, 18]);
}

/// The source has left as its ability resolves. Its last controller, who had taken it from its
/// owner, is "you", and the owner is one of their opponents.
#[test]
fn a_stolen_source_that_left_asks_the_opponent_of_its_last_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let plotter = g.give(me, PLOTTER.name, Zone::Battlefield);
    g.s.board().set_controller(plotter, them);
    casts(&mut g, me, SCHEME.name);
    g.pick(Opt::Player(them));
    g.pass_both();
    faces(&mut g, them, 0);
    assert_eq!(g.s.object(plotter).zone(), Zone::Graveyard);
    g.pass_both();
    faces(&mut g, me, 1);
    assert_eq!(lives(&g), [18, 25]);
}

/// Each source adds one choice and none replaces the choices it added (see CR 614.5).
#[test]
fn each_source_makes_an_opponent_face_the_choice_once_more() {
    for sources in 0..3 {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        for _ in 0..sources {
            g.give(me, ENCORE.name, Zone::Battlefield);
        }
        casts(&mut g, me, SCHEME.name);
        g.pick(Opt::Player(them));
        g.pass_both();
        for _ in 0..=sources {
            faces(&mut g, them, 1);
        }
        assert_eq!(g.current().prompt.purpose, Purpose::Priority);
        assert_eq!(lives(&g), [25 + 5 * sources, 18 - 2 * sources]);
    }
}

#[test]
fn a_player_faces_their_own_choice_once_and_an_opponents_source_repeats_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, ENCORE.name, Zone::Battlefield);
    casts(&mut g, me, SCHEME.name);
    g.pick(Opt::Player(me));
    g.pass_both();
    faces(&mut g, me, 1);
    assert_eq!(lives(&g), [23, 20]);
    // The source's controller matters, not the controller of what asks for the choice.
    g.main(them);
    casts(&mut g, them, SCHEME.name);
    g.pick(Opt::Player(them));
    g.pass_both();
    faces(&mut g, them, 0);
    faces(&mut g, them, 1);
    assert_eq!(lives(&g), [23, 23]);
}

/// The life that `player`'s Fractured gains them, with the mode at `chosen` if they are asked.
fn fractured(g: &mut Game, player: Seat, chosen: Option<u8>) -> i64 {
    let before = i64::from(g.s.player(player).life());
    casts(g, player, FRACTURED.name);
    g.pass_both();
    let question = g.current();
    assert_eq!(question.kind == DecisionKind::Mode, chosen.is_some());
    if let Some(chosen) = chosen {
        assert_eq!((question.player, question.len()), (player, 3));
        g.pick(Opt::Number(chosen));
    }
    g.pass_both();
    i64::from(g.s.player(player).life()) - before
}

#[test]
fn a_mode_is_random_until_its_own_controller_has_discarded_this_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    assert!([1, 10, 100].contains(&fractured(&mut g, me, None)));
    // An opponent's discard is not yours.
    g.main(them);
    g.give(them, LAND.name, Zone::Hand);
    casts(&mut g, them, DISCARD.name);
    g.pass_both();
    g.main(me);
    assert!([1, 10, 100].contains(&fractured(&mut g, me, None)));
    g.main(them);
    assert_eq!(fractured(&mut g, them, Some(1)), 10);
    assert_eq!(fractured(&mut g, them, Some(2)), 100);
}
