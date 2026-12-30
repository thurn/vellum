//! "Starting with you, each player votes for [one] or [other]" ([`ChoiceEffect::Vote`]): who
//! votes when, what each option's votes do, and what else can happen to the source
//! ([CR 701.38a](https://yawgatog.com/resources/magic-rules/#R70138a)).

mod mandatory;

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::ObjectAbility;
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

/// "While voting, you may vote an additional time."
static SPEAKER: CardDef = card(
    "Test Speaker",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MayVoteAgain,
            when: When::AsUsual,
        })])],
);

/// "Each player secretly votes for first, second, or third, then those votes are revealed."
static BALLOT: CardDef = card(
    "Test Ballot",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::secret_vote(
            OPTIONS,
            &sequence(&[gains(0), gains(1)]),
        ))])],
);

/// "Whenever players finish voting, each opponent who voted for a choice you voted for gains 3 life.
/// Each opponent who voted for a choice you didn't vote for gains 10 life."
static WITNESS: CardDef = card(
    "Test Witness",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::voting_finished()).effect(&sequence(&[
                gain_life(Players::VotingWithYou(true), 3),
                gain_life(Players::VotingWithYou(false), 10),
            ])),
        ])],
);

/// "{0}: Copy target activated or triggered ability."
static ECHO: CardDef = card(
    "Test Echo",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::ability())
            .effect(&copy_spell(target()))])],
);

/// "You choose how each player votes this turn."
static PUPPETEER: CardDef = card(
    "Test Puppeteer",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::ChangeRule {
            rule: &RuleChange {
                players: Players::You,
                what: Governed::ChooseVotes,
                when: When::AsUsual,
            },
            duration: Duration::EndOfTurn,
        })])],
);

/// "Each player votes for first, second, or third."
static MOOT: CardDef = card(
    "Test Moot",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&TALLY)])],
);

/// "While voting, you get an additional vote."
static DELEGATE: CardDef = card(
    "Test Delegate",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::VotesAgain,
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &COUNCIL, &PARTING, &PAUSING, &SPEAKER, &BALLOT, &WITNESS, &ECHO, &PUPPETEER, &MOOT,
    &DELEGATE,
]);
const DECK: &[(u8, &str)] = &[
    (13, LAND.name),
    (2, WITNESS.name),
    (1, ECHO.name),
    (3, SPEAKER.name),
    (2, BALLOT.name),
    (3, COUNCIL.name),
    (2, PARTING.name),
    (2, PAUSING.name),
    (4, PUPPETEER.name),
    (2, MOOT.name),
    (3, DELEGATE.name),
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
            g.pick(Opt::Number(answers[voters.len()]));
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

/// Answers the open vote of `player` with `answer`, or declines it with `None`. `again` is whether it
/// is an additional vote, the only kind that may be declined.
fn votes(g: &mut Game, player: Seat, again: bool, answer: Option<u8>) {
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Vote, player));
    assert_eq!(d.len(), OPTIONS.len() + usize::from(again), "{d:?}");
    g.pick(answer.map_or(Opt::Done, Opt::Number));
}

/// `player` casts the Ballot, which then asks for its first vote.
fn ballot(g: &mut Game, player: Seat) {
    let spell = g.give(player, BALLOT.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

/// The votes of one player come together, before the next player's (see CR 701.38d).
#[test]
fn each_source_gives_its_controller_a_vote_they_may_decline() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    g.give(me, SPEAKER.name, Zone::Battlefield);
    g.give(me, SPEAKER.name, Zone::Battlefield);
    let before = g.s.player(me).life();
    ballot(&mut g, me);
    votes(&mut g, me, false, Some(0));
    votes(&mut g, me, true, None);
    votes(&mut g, me, true, Some(1));
    votes(&mut g, them, false, Some(0));
    assert_eq!(g.s.player(me).life(), before + 3);
}

#[test]
fn a_stolen_source_gives_the_vote_to_its_new_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let speaker = g.give(me, SPEAKER.name, Zone::Battlefield);
    g.s.board().set_controller(speaker, them);
    ballot(&mut g, me);
    votes(&mut g, me, false, Some(2));
    votes(&mut g, them, false, Some(2));
    votes(&mut g, them, true, None);
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
}

/// The answers recorded so far, in states dealt for `viewer`, by their place in the vote.
fn dealt(g: &Game, viewer: Seat) -> Vec<std::collections::BTreeSet<usize>> {
    let observation = vellum_kernel::Observation::new(&g.s, viewer);
    let mut rng = vellum_kernel::rng::SplitMix64::new(17);
    let mut seen = Vec::new();
    for _ in 0..80 {
        let world = observation.determinize(&g.t, &mut rng);
        let vellum_kernel::state::Pending::Resolving(paused) = world.pending() else {
            panic!("a vote is open");
        };
        seen.resize_with(paused.record.len(), std::collections::BTreeSet::new);
        for (seen, &answer) in seen.iter_mut().zip(paused.record.as_slice()) {
            seen.insert(usize::from(answer));
        }
    }
    seen
}

/// A state dealt for one player keeps their own votes and may hold any vote of the others, an
/// additional one and the decline of it included.
#[test]
fn a_state_dealt_for_a_player_hides_the_other_votes_and_keeps_theirs() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    g.give(me, SPEAKER.name, Zone::Battlefield);
    g.give(them, SPEAKER.name, Zone::Battlefield);
    ballot(&mut g, me);
    votes(&mut g, me, false, Some(2));
    // The voter's first vote is hidden while they are asked for their second.
    let any = |answers: usize| (0..answers).collect::<std::collections::BTreeSet<_>>();
    let only = |answer: usize| std::iter::once(answer).collect();
    assert_eq!(dealt(&g, them), [any(3)]);
    assert_eq!(dealt(&g, me), [only(2)]);
    votes(&mut g, me, true, Some(1));
    votes(&mut g, them, false, Some(1));
    assert_eq!(dealt(&g, them), [any(3), any(4), only(1)]);
    assert_eq!(dealt(&g, me), [only(2), only(1), any(3)]);
    votes(&mut g, them, true, None);
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
}

/// Passes until the stack is empty, and says how much life `g.me` and `g.them` gained since
/// `before`.
fn gained(g: &mut Game, before: [i64; 2]) -> [i64; 2] {
    // Whatever triggered goes on the stack before the next decision.
    g.decide();
    while !g.s.stack().is_empty() {
        g.pick(Opt::Pass);
    }
    let now = lives(g);
    [now[0] - before[0], now[1] - before[1]]
}

fn lives(g: &Game) -> [i64; 2] {
    [g.me, g.them].map(|player| i64::from(g.s.player(player).life()))
}

/// An opponent with a vote of each kind is in both groups, and is in a group once (CR 701.38d).
#[test]
fn an_opponent_with_two_votes_voted_both_with_you_and_apart() {
    for (second, expected) in [(Some(0), [1, 13]), (Some(2), [0, 3]), (None, [0, 3])] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        g.main(me);
        g.give(me, WITNESS.name, Zone::Battlefield);
        g.give(them, SPEAKER.name, Zone::Battlefield);
        let before = lives(&g);
        ballot(&mut g, me);
        votes(&mut g, me, false, Some(2));
        votes(&mut g, them, false, Some(2));
        votes(&mut g, them, true, second);
        assert_eq!(gained(&mut g, before), expected, "{second:?}");
    }
}

/// "A copy of a spell or ability is controlled by the player under whose control it was put on the
/// stack" (CR 707.10), so an opponent's copy compares the votes with that opponent's own.
#[test]
fn a_copy_compares_the_votes_with_those_of_its_own_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let witness = g.give(me, WITNESS.name, Zone::Battlefield);
    let echo = g.give(them, ECHO.name, Zone::Battlefield);
    let before = lives(&g);
    ballot(&mut g, me);
    votes(&mut g, me, false, Some(2));
    votes(&mut g, them, false, Some(0));
    while g.decide().player != them {
        g.pick(Opt::Pass);
    }
    g.pick(Opt::Activate {
        slot: echo,
        ability: ObjectAbility::own(0),
    });
    if g.current().prompt.purpose == Purpose::Target {
        g.choose(Choice(0));
    }
    // The ballot is kept although the permanent that asked about it has left.
    g.s.board().place(witness, Zone::Graveyard).unwrap();
    // The opponent's vote gave the caster 1 life and the copy gave them 10. The original gave the
    // opponent 10.
    assert_eq!(gained(&mut g, before), [11, 10]);
}

/// `player` casts `spell`, and both players pass.
fn resolves(g: &mut Game, player: Seat, spell: &CardDef) {
    let slot = g.give(player, spell.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
}

/// Answers the open vote, which `chooser` is asked for `voter`, with `answer`. It can't be declined.
fn votes_for(g: &mut Game, chooser: Seat, voter: Seat, answer: u8) {
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Vote, chooser));
    let of_another = (chooser != voter).then_some(voter.get());
    assert_eq!(d.prompt.votes_for(), of_another);
    assert_eq!(d.len(), OPTIONS.len(), "{d:?}");
    g.pick(Opt::Number(answer));
}

/// Whether `voter` votes an additional time.
fn takes_another(g: &mut Game, voter: Seat, yes: bool) {
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::MayVoteAgain, voter));
    g.pick(if yes { Opt::Yes } else { Opt::No });
}

/// One player is asked for every vote, and the player whose vote it is stays the voter. A player with
/// an additional vote decides whether to take it.
#[test]
fn one_player_chooses_every_vote_but_not_whether_another_is_taken() {
    for taken in [true, false] {
        let mut g = game();
        g.x = crate::facade::Scratch::recording();
        let (me, them) = (g.me, g.them);
        g.main(me);
        g.give(them, SPEAKER.name, Zone::Battlefield);
        resolves(&mut g, me, &PUPPETEER);
        let before = g.s.player(me).life();
        resolves(&mut g, me, &MOOT);
        votes_for(&mut g, me, me, 0);
        votes_for(&mut g, me, them, 1);
        takes_another(&mut g, them, taken);
        if taken {
            votes_for(&mut g, me, them, 1);
        }
        let gained = if taken { 21 } else { 11 };
        assert_eq!(g.s.player(me).life(), before + gained);
        let voters: Vec<Seat> = (g.x.events.drain())
            .filter_map(|event| match event {
                crate::facade::replacement::event::Event::Voted { player, .. } => Some(player),
                _ => None,
            })
            .collect();
        assert_eq!(voters[..2], [me, them]);
        assert_eq!(voters.len(), if taken { 3 } else { 2 });
    }
}

/// Of two such effects the one that began last is obeyed, and neither outlasts the turn.
#[test]
fn the_latest_effect_says_who_chooses_and_the_turn_ends_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    resolves(&mut g, me, &PUPPETEER);
    assert_eq!(g.s.chooser_of_votes(&g.t), Some(me));
    let answer = g.give(them, PUPPETEER.name, Zone::Hand);
    g.choose(Choice(0));
    g.pick(cast(answer));
    g.pass_both();
    assert_eq!(g.s.chooser_of_votes(&g.t), Some(them));
    g.main(me);
    resolves(&mut g, me, &MOOT);
    votes_for(&mut g, them, me, 2);
    votes_for(&mut g, them, them, 2);
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
    assert_eq!(upkeep(&mut g, &[]).0, []);
    assert_eq!(g.s.chooser_of_votes(&g.t), None);
}

/// In a secret vote each player first says whether they take their additional votes, which everyone
/// may know. The votes after that are the chooser's secret.
#[test]
fn votes_one_player_chooses_in_secret_are_hidden_from_the_voters() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    g.give(me, SPEAKER.name, Zone::Battlefield);
    g.give(them, SPEAKER.name, Zone::Battlefield);
    resolves(&mut g, me, &PUPPETEER);
    ballot(&mut g, me);
    let any = || (0..3).collect::<std::collections::BTreeSet<_>>();
    let only = |answer: usize| std::iter::once(answer).collect();
    takes_another(&mut g, me, false);
    assert_eq!(dealt(&g, them), [only(1)]);
    takes_another(&mut g, them, true);
    votes_for(&mut g, me, me, 2);
    votes_for(&mut g, me, them, 1);
    // No, yes, then the two votes.
    assert_eq!(dealt(&g, them), [only(1), only(0), any(), any()]);
    assert_eq!(dealt(&g, me), [only(1), only(0), only(2), only(1)]);
    votes_for(&mut g, me, them, 0);
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
}
