//! "Starting with you, each player votes for [one] or [other]" ([`ChoiceEffect::Vote`]): who
//! votes when, what each option's votes do, and what else can happen to the source
//! ([CR 701.38a](https://yawgatog.com/resources/magic-rules/#R70138a)).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Opt, Profile};

const OPTIONS: &[&str] = &["first", "second", "third"];

const fn gains(option: u8) -> Effect {
    Effect::GainLife {
        player: Players::You,
        amount: Amount::Votes(option),
    }
}

/// Its controller gains 1 life for each first vote and 10 for each second one. Third votes do
/// nothing.
static TALLY: Effect = Effect::vote(
    OPTIONS,
    &sequence(&[
        gains(0),
        Effect::GainLife {
            player: Players::You,
            amount: Amount::Times(10, &Amount::Votes(1)),
        },
    ]),
);

/// Votes at the beginning of every upkeep, whoever's turn it is.
static COUNCIL: CardDef = card(
    "Test Council",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .effect(&TALLY),
        ])],
);

/// Leaves before its own ability has the players vote.
static PARTING: CardDef = card(
    "Test Parting Council",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .effect(&sequence(&[sacrifice(this()), TALLY])),
        ])],
);

/// Asks its controller something else between the votes and what counts them.
static PAUSING: CardDef = card(
    "Test Pausing Council",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
                &Effect::vote(
                    OPTIONS,
                    &sequence(&[may(you(), &gain_life(you(), 100)), gains(0)]),
                ),
            ),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &COUNCIL, &PARTING, &PAUSING]);
const DECK: &[(u8, &str)] = &[
    (20, LAND.name),
    (3, COUNCIL.name),
    (2, PARTING.name),
    (2, PAUSING.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Plays from the end of `g.them`'s turn through the upkeep of `g.me`, answering each vote with
/// the next of `answers`. Who was asked to vote, in order, and the life each player gained.
fn upkeep(g: &mut Game, answers: &[u8]) -> (Vec<Seat>, i64, i64) {
    let life = |g: &Game, player| i64::from(g.s.player(player).life());
    let before = (life(g, g.me), life(g, g.them));
    g.at(g.them, TurnStep::End);
    let turn = g.s.turn().number() + 1;
    let mut voters = Vec::new();
    loop {
        let d = g.decide();
        if g.s.turn().number() == turn && g.s.turn().step() != TurnStep::Upkeep {
            assert_eq!(voters.len(), answers.len(), "every answer was used");
            let gained = (life(g, g.me) - before.0, life(g, g.them) - before.1);
            return (voters, gained.0, gained.1);
        }
        if d.prompt.purpose == Purpose::Vote {
            assert_eq!(d.len(), OPTIONS.len(), "a player can't abstain: {d:?}");
            g.pick(Opt::Number(answers[voters.len()].into()));
            voters.push(d.player);
        } else {
            // Yes, where a player may do something.
            let yes = index_of(&d, Opt::Yes).unwrap_or(Choice(0));
            g.choose(yes);
        }
    }
}

#[test]
fn the_controller_votes_first_and_every_vote_counts() {
    // The ability of a player whose turn it is not still starts with that player.
    let mut g = game();
    g.give(g.them, COUNCIL.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    assert_eq!(upkeep(&mut g, &[0, 1]), (vec![them, me], 0, 11));
    // No vote for an option is no life for it.
    assert_eq!(upkeep_of(&[1, 1]), (0, 20));
    assert_eq!(upkeep_of(&[0, 0]), (0, 2));
    assert_eq!(upkeep_of(&[2, 2]), (0, 0));
}

/// The life gained from the votes for `g.them`'s one Council.
fn upkeep_of(answers: &[u8]) -> (i64, i64) {
    let mut g = game();
    g.give(g.them, COUNCIL.name, Zone::Battlefield);
    let (_, mine, theirs) = upkeep(&mut g, answers);
    (mine, theirs)
}

#[test]
fn each_of_two_votes_has_tallies_of_its_own() {
    let mut g = game();
    g.give(g.me, COUNCIL.name, Zone::Battlefield);
    g.give(g.them, COUNCIL.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    // The ability of the player whose turn it is goes on the stack first and resolves last.
    assert_eq!(
        upkeep(&mut g, &[0, 0, 1, 1]),
        (vec![them, me, me, them], 20, 2)
    );
}

#[test]
fn the_new_controller_of_a_stolen_permanent_votes_first_and_gains() {
    let mut g = game();
    let stolen = g.give(g.them, COUNCIL.name, Zone::Battlefield);
    g.s.board().set_controller(stolen, g.me);
    let (me, them) = (g.me, g.them);
    assert_eq!(upkeep(&mut g, &[1, 0]), (vec![me, them], 11, 0));
}

#[test]
fn the_players_vote_although_the_source_has_left() {
    let mut g = game();
    let parting = g.give(g.me, PARTING.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    assert_eq!(upkeep(&mut g, &[1, 0]), (vec![me, them], 11, 0));
    assert_eq!(g.s.object(parting).zone(), Zone::Graveyard);
}

#[test]
fn the_votes_are_kept_while_another_question_is_open() {
    let mut g = game();
    g.give(g.me, PAUSING.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    assert_eq!(upkeep(&mut g, &[0, 0]), (vec![me, them], 102, 0));
}
