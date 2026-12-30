//! What players vote for or choose in secret ([`ChoiceEffect::asks_in_secret`]) in a game of
//! three: who is asked, what they are offered, and that no one learns an answer before all are
//! revealed. P0 has the ability.

mod pairs;

use std::collections::BTreeSet;

use vellum_card::effect::build::choose_hand_count;
use vellum_card::prelude::*;
use vellum_card::{NumberRank, Purpose};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::format::Format;
use vellum_kernel::rng::SplitMix64;
use vellum_kernel::state::Pending;

use crate::LAND;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Event;
use crate::facade::state::ZoneKey;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};

/// "{0}: Each player secretly votes for another player, then those votes are revealed. Each opponent
/// loses 1 life for each vote they received. You gain 5 life for each vote you received."
static BALLOT: CardDef = card(
    "Test Ballot",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::secret_player_vote(
                &lose_life(that_player(), 1),
                &gain_life(you(), 5),
            )),
        ])],
);

/// "{0}: Each opponent secretly chooses stay or go, then the choices are revealed. If each opponent
/// chose stay, they each lose 1 life. If each opponent chose go, they each lose 2 life. Otherwise,
/// each opponent who chose stay loses 5 life."
static STANDOFF: CardDef = card(
    "Test Standoff",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::secret_binary(
                ["stay", "go"],
                [
                    &lose_life(each_opponent(), 1),
                    &lose_life(each_opponent(), 2),
                ],
                &lose_life(Players::WithNumber(NumberRank::ChoseFirst), 5),
            )),
        ])],
);

/// "While voting, you may vote an additional time."
static SPEAKER: CardDef = card(
    "Test Speaker",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MayVoteAgain,
            when: When::AsUsual,
        })])],
);

/// "{0}: You and target opponent each secretly choose 1, 2, or 3. Then those choices are revealed.
/// If they match, you gain 5 life. Otherwise, you lose 1 life."
static LOCK: CardDef = card(
    "Test Lock",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::secret_numbers(you_and_target_player(), 3),
                if_else(Condition::Did, &gain_life(you(), 5), &lose_life(you(), 1)),
            ]))])],
);

/// "{0}: You and target opponent each secretly choose a creature that player controls. Then those
/// choices are revealed, and that player sacrifices those creatures."
static AMBUSH: CardDef = card(
    "Test Ambush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::secret_selections(
                    you_and_target_player(),
                    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                ),
                sacrifice(those()),
            ]))])],
);

/// "{0}: Each player secretly votes for a player, then those votes are revealed. Each player gains 1
/// life for each vote they received. Each player who received no votes loses 5 life."
static POLL: CardDef = card(
    "Test Poll",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::secret_vote_for_players(&sequence(&[
                for_each_player(
                    each_player(),
                    &Effect::GainLife {
                        player: Players::ThatPlayer,
                        amount: Amount::VotesReceived,
                    },
                ),
                lose_life(Players::WithNumber(NumberRank::NoVotes), 5),
            ]))),
        ])],
);

/// "{0}: Each player secretly votes for a creature you don't control, then those votes are revealed.
/// Destroy each creature with two or more votes."
static HUNT: CardDef = card(
    "Test Hunt",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::secret_vote_for_creatures(
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
                &Effect::ForEachObject {
                    objects: Objects::Those,
                    effect: &if_then(
                        Condition::Compare(
                            Amount::VotesReceived,
                            Comparison::AtLeast,
                            Amount::Fixed(2),
                        ),
                        &destroy(Objects::Each),
                    ),
                },
            )),
        ])],
);

/// "{0}: Each player secretly chooses a creature they control and a creature they don't control.
/// Then those choices are revealed. Destroy each creature chosen this way."
static CALL: CardDef = card(
    "Test Call",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::secret_creature_pair(),
            destroy(those()),
        ]))])],
);

/// "{0}: You choose how each player votes this turn."
static PUPPETEER: CardDef = card(
    "Test Puppeteer",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(
            &[Ability::activated(Cost::NONE).effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::ChooseVotes,
                    when: When::AsUsual,
                },
                duration: Duration::EndOfTurn,
            })],
        )],
);

/// A 1/1 creature.
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BALLOT, &STANDOFF, &SPEAKER, &LOCK, &AMBUSH, &CALL, &PUPPETEER, &BEAR, &POLL, &HUNT,
]);
const DECK: &Decklist = &[
    (42, LAND.name),
    (2, POLL.name),
    (2, HUNT.name),
    (2, BALLOT.name),
    (2, STANDOFF.name),
    (2, SPEAKER.name),
    (2, LOCK.name),
    (2, AMBUSH.name),
    (2, CALL.name),
    (2, PUPPETEER.name),
    (4, BEAR.name),
];

struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Table {
    /// P0's first main phase, with the ability of `source` resolving and its first question open.
    /// An ability that targets an opponent targets P2.
    fn asking(source: &str) -> Table {
        Table::asking_with(source, &[])
    }

    /// [`Table::asking`] where each of `speakers` controls the Speaker.
    fn asking_with(source: &str, speakers: &[Seat]) -> Table {
        Table::asking_on_turn_of(Seat::P0, source, speakers)
    }

    /// [`Table::asking_with`] in the first main phase of `active`.
    fn asking_on_turn_of(active: Seat, source: &str, speakers: &[Seat]) -> Table {
        Table::asking_among(active, source, speakers, |_, _| {})
    }

    /// [`Table::asking_on_turn_of`] after `arrange` has changed the battlefield.
    fn asking_among(
        active: Seat,
        source: &str,
        speakers: &[Seat],
        arrange: impl FnOnce(&GameTable, &mut State<Large>),
    ) -> Table {
        let sideboards: [&Decklist; 3] = [&[]; 3];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 3], &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, active, TurnStep::PrecombatMain);
        let library = s.zone(ZoneKey::Of(Seat::P0, Zone::Library));
        let slot = crate::fixture_slots(library)
            .find(|&slot| s.definition_name(&t, slot) == source)
            .unwrap();
        s.board().place(slot, Zone::Battlefield).unwrap();
        for &speaker in speakers {
            let library = s.zone(ZoneKey::Of(speaker, Zone::Library));
            let slot = crate::fixture_slots(library)
                .find(|&slot| s.definition_name(&t, slot) == SPEAKER.name)
                .unwrap();
            s.board().place(slot, Zone::Battlefield).unwrap();
        }
        arrange(&t, &mut s);
        crate::facade::rederive(&mut s, &t).unwrap();
        let x = Scratch::recording();
        let mut g = Table { t, s, x };
        while g.decide().player != Seat::P0 {
            g.pick(Opt::Pass);
        }
        g.pick(Opt::Activate {
            slot,
            ability: ObjectAbility::own(0),
        });
        if g.decide().kind == DecisionKind::Target {
            g.pick(Opt::Player(Seat::P2));
        }
        for _ in 0..3 {
            if g.decide().candidates.option(Choice(0)) == Some(Opt::Pass) {
                g.pick(Opt::Pass);
            }
        }
        g
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn pick(&mut self, wanted: Opt<Large>) {
        let d = self.decide();
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(wanted))
            .unwrap_or_else(|| panic!("no {wanted:?} in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
        // The game goes on to its next question, or the ability has resolved.
        self.decide();
    }

    fn life(&self) -> [i64; 3] {
        [Seat::P0, Seat::P1, Seat::P2]
            .map(|player| vellum_kernel::Number::to_i64(self.s.player(player).life()))
    }

    /// The answers recorded so far, by place, that states dealt for `viewer` hold.
    fn dealt_answers(&self, viewer: Seat) -> Vec<BTreeSet<usize>> {
        let observation = vellum_kernel::Observation::new(&self.s, viewer);
        let mut rng = SplitMix64::new(17);
        let mut seen: Vec<BTreeSet<usize>> = Vec::new();
        for _ in 0..60 {
            let world = observation.determinize(&self.t, &mut rng);
            let Pending::Resolving(paused) = world.pending() else {
                panic!("no question is open");
            };
            let record = paused.record.as_slice();
            seen.resize_with(record.len(), BTreeSet::new);
            for (place, &answer) in record.iter().enumerate() {
                seen[place].insert(usize::from(answer));
            }
        }
        seen
    }

    /// Who the events so far say made a choice that was then revealed.
    fn revealed(&mut self) -> Vec<Seat> {
        (self.x.events.drain())
            .filter_map(|event| match event {
                Event::Voted { player, .. }
                | Event::ValueChosen {
                    player,
                    value: ChosenValue::Player(_) | ChosenValue::Number(_),
                } => Some(player),
                _ => None,
            })
            .collect()
    }
}

/// CR 701.38a: each player in turn order from the controller votes for one of the others and may
/// not abstain. Nobody learns a vote before the last is cast.
#[test]
fn votes_for_players_stay_secret_until_all_are_cast() {
    let mut g = Table::asking(BALLOT.name);
    let seats = [Seat::P0, Seat::P1, Seat::P2];
    let votes = [Seat::P2, Seat::P2, Seat::P0];
    for (place, (voter, vote)) in seats.into_iter().zip(votes).enumerate() {
        let d = g.decide();
        assert_eq!((d.prompt.purpose, d.player), (Purpose::ChoosePlayer, voter));
        let offered: Vec<_> = d.candidates.options().collect();
        assert_eq!(offered.len(), 2, "{offered:?}");
        assert!(!offered.contains(&Opt::Player(voter)), "{offered:?}");
        // Each earlier vote is redrawn for everyone but the player who cast it.
        for viewer in seats {
            for (earlier, seen) in g.dealt_answers(viewer).into_iter().enumerate() {
                let known = if seats[earlier] == viewer { 1 } else { 2 };
                assert_eq!(seen.len(), known, "vote {earlier} as {viewer:?} at {place}");
            }
        }
        assert_eq!(g.revealed(), []);
        g.pick(Opt::Player(vote));
    }
    assert_eq!(g.revealed(), seats);
    assert_eq!(g.life(), [25, 20, 18]);
}

/// CR 701.38d: the additional vote comes straight after the first and may be declined. A state
/// dealt for another player hides both, and a choice that is no vote is made once.
#[test]
fn an_additional_vote_for_a_player_is_secret_and_optional() {
    for again in [Some(Seat::P2), Some(Seat::P0), None] {
        let mut g = Table::asking_with(BALLOT.name, &[Seat::P1]);
        g.pick(Opt::Player(Seat::P1));
        g.pick(Opt::Player(Seat::P2));
        let d = g.decide();
        assert_eq!(
            (d.prompt.purpose, d.player),
            (Purpose::ChoosePlayer, Seat::P1)
        );
        assert_eq!(d.len(), 3, "two players, or neither: {d:?}");
        g.pick(again.map_or(Opt::Done, Opt::Player));
        let answers = |viewer| {
            let seen = g.dealt_answers(viewer);
            seen.iter().map(BTreeSet::len).collect::<Vec<_>>()
        };
        assert_eq!(answers(Seat::P0), [1, 2, 3]);
        assert_eq!(answers(Seat::P1), [2, 1, 1]);
        assert_eq!(answers(Seat::P2), [2, 2, 3]);
        g.pick(Opt::Player(Seat::P1));
        let expected = match again {
            Some(Seat::P2) => [20, 18, 18],
            Some(_) => [25, 18, 19],
            None => [20, 18, 19],
        };
        assert_eq!(g.life(), expected);
    }
    let mut g = Table::asking_with(STANDOFF.name, &[Seat::P1]);
    g.pick(Opt::Number(0));
    assert_eq!(g.decide().player, Seat::P2);
}

/// CR 101.4: each opponent chooses in turn order, and nobody learns a choice before the last is
/// made. Where the choices differ, only those who chose the first word are affected.
#[test]
fn a_choice_of_two_words_stays_secret_until_all_have_chosen() {
    let answers = |first: u8, second: u8| {
        let mut g = Table::asking(STANDOFF.name);
        for (player, answer) in [(Seat::P1, first), (Seat::P2, second)] {
            let d = g.decide();
            assert_eq!((d.prompt.purpose, d.player), (Purpose::OneOf, player));
            assert_eq!(d.len(), 2);
            for viewer in [Seat::P0, Seat::P1, Seat::P2] {
                for seen in g.dealt_answers(viewer) {
                    let known = if viewer == Seat::P1 { 1 } else { 2 };
                    assert_eq!(seen.len(), known, "P1's choice as {viewer:?}");
                }
            }
            assert_eq!(g.revealed(), []);
            g.pick(Opt::Number(answer.into()));
        }
        assert_eq!(g.revealed(), [Seat::P1, Seat::P2]);
        g.life()
    };
    assert_eq!(answers(0, 0), [20, 19, 19]);
    assert_eq!(answers(1, 1), [20, 18, 18]);
    assert_eq!(answers(0, 1), [20, 15, 20]);
    assert_eq!(answers(1, 0), [20, 20, 15]);
}

/// CR 101.4: the controller and the targeted opponent choose in turn order from the active player.
/// The third player is never asked, and no one learns the first number before the second is
/// chosen.
#[test]
fn numbers_chosen_by_two_of_three_players_stay_secret_until_both_are_chosen() {
    let answers = |active: Seat, order: [Seat; 2], numbers: [u8; 2]| {
        let mut g = Table::asking_on_turn_of(active, LOCK.name, &[]);
        for (player, number) in order.into_iter().zip(numbers) {
            let d = g.decide();
            assert_eq!((d.prompt.purpose, d.player), (Purpose::OneOf, player));
            let offered: Vec<_> = d.candidates.options().collect();
            assert_eq!(offered, [1u8, 2, 3].map(|n| Opt::Number(n.into())));
            for viewer in [Seat::P0, Seat::P1, Seat::P2] {
                for seen in g.dealt_answers(viewer) {
                    let known = if viewer == order[0] { 1 } else { 3 };
                    assert_eq!(seen.len(), known, "{:?}'s number as {viewer:?}", order[0]);
                }
            }
            assert_eq!(g.revealed(), []);
            g.pick(Opt::Number(number.into()));
        }
        assert_eq!(g.revealed(), order);
        g.life()
    };
    let yours = [Seat::P0, Seat::P2];
    assert_eq!(answers(Seat::P0, yours, [2, 2]), [25, 20, 20]);
    assert_eq!(answers(Seat::P0, yours, [1, 3]), [19, 20, 20]);
    let theirs = [Seat::P2, Seat::P0];
    assert_eq!(answers(Seat::P1, theirs, [3, 3]), [25, 20, 20]);
    assert_eq!(answers(Seat::P2, theirs, [3, 1]), [19, 20, 20]);
}

/// Puts `n` Bears of `player`'s onto the battlefield, a card each.
fn bears(t: &GameTable, s: &mut State<Large>, player: Seat, n: usize) {
    let library = s.zone(ZoneKey::Of(player, Zone::Library));
    let found: Vec<_> = crate::fixture_slots(library)
        .filter(|&slot| s.definition_name(t, slot) == BEAR.name)
        .take(n)
        .collect();
    for slot in found {
        s.board().place(slot, Zone::Battlefield).unwrap();
    }
}

impl Table {
    /// Answers the open question with the choice at `place`.
    fn choose(&mut self, place: usize) {
        self.decide();
        apply(
            &mut self.s,
            &self.t,
            &mut self.x,
            &mut Replay,
            Choice::at(place),
        );
        self.decide();
    }

    /// How many Bears `player` controls, each of a stack of tokens counted.
    fn bears_of(&self, player: Seat) -> u64 {
        let bears = (self.s.permanents().slots()).filter(|slot| {
            self.s.definition_name(&self.t, slot) == BEAR.name && self.s.controller(slot) == player
        });
        bears.sum(|slot| self.s.multiplicity(slot))
    }
}

/// CR 101.4, CR 608.2d: the controller and the targeted opponent choose in turn order among that
/// opponent's creatures. The third player is never asked, nobody learns the first choice before the
/// second is made, and the creatures chosen are sacrificed once each.
#[test]
fn creatures_chosen_by_two_of_three_players_stay_secret_and_are_sacrificed_together() {
    let answers = |active: Seat, order: [Seat; 2], places: [usize; 2]| {
        let mut g = Table::asking_among(active, AMBUSH.name, &[], |t, s| {
            for (player, n) in [(Seat::P0, 1), (Seat::P1, 1), (Seat::P2, 3)] {
                bears(t, s, player, n);
            }
        });
        for (player, place) in order.into_iter().zip(places) {
            let d = g.decide();
            assert_eq!((d.prompt.purpose, d.player), (Purpose::Choose, player));
            assert_eq!(d.kind, DecisionKind::ChooseObject, "no one may abstain");
            assert_eq!(d.len(), 3, "{d:?}");
            for choice in (0..3).map(Choice::at) {
                let slot = d.candidates.object(choice).expect("a creature");
                assert_eq!(g.s.controller(slot), Seat::P2);
            }
            for viewer in [Seat::P0, Seat::P1, Seat::P2] {
                for seen in g.dealt_answers(viewer) {
                    let known = if viewer == order[0] { 1 } else { 3 };
                    assert_eq!(seen.len(), known, "{:?}'s choice as {viewer:?}", order[0]);
                }
            }
            let told =
                (g.x.events.drain()).any(|event| matches!(event, Event::PermanentAffected { .. }));
            assert!(!told, "nothing is revealed before both have chosen");
            g.choose(place);
        }
        let told = (g.x.events.drain())
            .filter(|event| matches!(event, Event::PermanentAffected { .. }))
            .count();
        assert_eq!(told, 2, "both choices are revealed");
        [Seat::P0, Seat::P1, Seat::P2].map(|player| g.bears_of(player))
    };
    let yours = [Seat::P0, Seat::P2];
    assert_eq!(answers(Seat::P0, yours, [0, 2]), [1, 1, 1]);
    assert_eq!(answers(Seat::P0, yours, [1, 1]), [1, 1, 2]);
    let theirs = [Seat::P2, Seat::P0];
    assert_eq!(answers(Seat::P1, theirs, [2, 1]), [1, 1, 1]);
    assert_eq!(answers(Seat::P2, theirs, [0, 0]), [1, 1, 2]);
}

/// A lone creature is chosen by both without asking, and with none to choose nothing happens. Of
/// identical tokens, which the state keeps as one stack, two players may choose different ones.
#[test]
fn a_secret_choice_among_few_creatures_or_identical_tokens() {
    for n in [0, 1] {
        let mut g = Table::asking_among(Seat::P0, AMBUSH.name, &[], |t, s| {
            bears(t, s, Seat::P2, n);
        });
        assert_eq!(g.decide().kind, DecisionKind::Priority);
        assert_eq!(g.bears_of(Seat::P2), 0);
    }
    for (places, left) in [([0, 1], 3), ([0, 0], 4), ([1, 1], 4)] {
        let mut g = Table::asking_among(Seat::P0, AMBUSH.name, &[], |t, s| {
            crate::mana_stacks::token_stack(t, s, Seat::P2, &BEAR, 5);
        });
        for place in places {
            let d = g.decide();
            assert_eq!(d.len(), 2, "one token, or one of the rest: {d:?}");
            g.choose(place);
        }
        assert_eq!(g.bears_of(Seat::P2), left, "{places:?}");
    }
}

/// CR 701.38a: each player may vote for themselves too, and nobody learns a vote before the last. The
/// additional vote may be declined.
#[test]
fn votes_for_any_player_stay_secret_and_count_for_each_player() {
    let seats = [Seat::P0, Seat::P1, Seat::P2];
    let mut g = Table::asking(POLL.name);
    for (place, vote) in [Seat::P1, Seat::P1, Seat::P0].into_iter().enumerate() {
        let d = g.decide();
        assert_eq!(
            (d.prompt.purpose, d.player),
            (Purpose::ChoosePlayer, seats[place])
        );
        assert_eq!(d.len(), 3, "each player, the voter too: {d:?}");
        for viewer in seats {
            for (earlier, seen) in g.dealt_answers(viewer).into_iter().enumerate() {
                let known = if seats[earlier] == viewer { 1 } else { 3 };
                assert_eq!(seen.len(), known, "vote {earlier} as {viewer:?} at {place}");
            }
        }
        assert_eq!(g.revealed(), []);
        g.pick(Opt::Player(vote));
    }
    assert_eq!(g.revealed(), seats);
    assert_eq!(g.life(), [21, 22, 15]);

    let mut g = Table::asking_with(POLL.name, &[Seat::P0]);
    g.pick(Opt::Player(Seat::P0));
    assert_eq!(g.decide().len(), 4, "three players, or none");
    g.pick(Opt::Done);
    let seen = g.dealt_answers(Seat::P1);
    assert_eq!(seen.iter().map(BTreeSet::len).collect::<Vec<_>>(), [3, 4]);
    g.pick(Opt::Player(Seat::P0));
    g.pick(Opt::Player(Seat::P0));
    assert_eq!(g.life(), [23, 15, 15]);
}

/// CR 701.38a: everyone votes among the creatures that the controller doesn't control, each must vote,
/// and nobody learns a vote before the last. An additional vote may be declined.
#[test]
fn votes_for_a_creature_stay_secret_and_count_for_each_creature() {
    let arranged = |speakers: &[Seat]| {
        Table::asking_among(Seat::P0, HUNT.name, speakers, |t, s| {
            bears(t, s, Seat::P0, 1);
            bears(t, s, Seat::P1, 1);
            bears(t, s, Seat::P2, 1);
        })
    };
    let mut g = arranged(&[]);
    for (voter, place) in [(Seat::P0, 0), (Seat::P1, 1), (Seat::P2, 1)] {
        let d = g.decide();
        assert_eq!(
            (d.prompt.purpose, d.player, d.kind),
            (Purpose::Choose, voter, DecisionKind::ChooseObject)
        );
        assert_eq!(d.len(), 2, "neither P0's creature nor a pass: {d:?}");
        for viewer in [Seat::P0, Seat::P1, Seat::P2] {
            for (earlier, seen) in g.dealt_answers(viewer).into_iter().enumerate() {
                let known = if earlier == usize::from(viewer.get()) {
                    1
                } else {
                    2
                };
                assert_eq!(seen.len(), known, "vote {earlier} as {viewer:?}");
            }
        }
        g.choose(place);
    }
    let left = [Seat::P0, Seat::P1, Seat::P2].map(|player| g.bears_of(player));
    assert_eq!(left.iter().sum::<u64>(), 2);
    assert_eq!(left[0], 1);

    let mut g = arranged(&[Seat::P0]);
    g.choose(0);
    assert_eq!(g.decide().kind, DecisionKind::ChooseUpTo);
    let seen = g.dealt_answers(Seat::P1);
    assert_eq!(seen.iter().map(BTreeSet::len).collect::<Vec<_>>(), [2]);
    g.pick(Opt::Done);
    let seen = g.dealt_answers(Seat::P1);
    assert_eq!(seen.iter().map(BTreeSet::len).collect::<Vec<_>>(), [2, 3]);
    g.choose(1);
    g.choose(0);
    let left = [Seat::P0, Seat::P1, Seat::P2].map(|player| g.bears_of(player));
    assert_eq!(left.iter().sum::<u64>(), 2);
}

/// A lone creature gets every vote without asking, and with none nobody votes. Of identical tokens,
/// which the state keeps as one stack, players may vote for the same one or for different ones.
#[test]
fn votes_among_few_creatures_or_identical_tokens() {
    for n in [0, 1] {
        let mut g = Table::asking_among(Seat::P0, HUNT.name, &[], |t, s| {
            bears(t, s, Seat::P2, n);
        });
        assert_eq!(g.decide().kind, DecisionKind::Priority);
        assert_eq!(g.bears_of(Seat::P2), 0);
    }
    for (places, left) in [([0, 1, 2], 5), ([0, 0, 1], 4), ([2, 2, 2], 4)] {
        let mut g = Table::asking_among(Seat::P0, HUNT.name, &[], |t, s| {
            crate::mana_stacks::token_stack(t, s, Seat::P2, &BEAR, 5);
        });
        for place in places {
            assert_eq!(g.decide().len(), 3, "two tokens, or one of the rest");
            g.choose(place);
        }
        assert_eq!(g.bears_of(Seat::P2), left, "{places:?}");
    }
}

/// A player who leaves while others vote (see CR 800.4a) casts no vote and receives none.
#[test]
fn a_player_who_leaves_while_others_vote_is_no_longer_offered() {
    let mut g = Table::asking(BALLOT.name);
    g.pick(Opt::Player(Seat::P2));
    concede(&mut g.s, &g.t, &mut g.x, Seat::P2);
    g.decide();
    // The two players left have one another to vote for, so neither is asked.
    assert_eq!(g.life()[..2], [25, 19]);
}

/// "{0}: Your opponent chooses a card from their hand. Look at that card. You may cast it without
/// paying its mana cost."
static PEEK: CardDef = card(
    "Test Peek",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            choose_hand_count(&Players::EachOpponent, Amount::Fixed(1)),
            look_at(you(), those()),
            may_cast_free(you(), those()),
        ]))])],
);

/// A card that can be cast for nothing.
static PRIZE: CardDef = card(
    "Test Prize",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static PEEK_CARDS: CardTable = CardTable::new(&[&LAND, &PEEK, &PRIZE, &STANDOFF]);
const PEEK_DECK: &Decklist = &[
    (30, LAND.name),
    (2, PEEK.name),
    (14, PRIZE.name),
    (14, STANDOFF.name),
];

/// A card an opponent picked from their hand is the one the caster is offered, also in a state
/// dealt for the caster, where the cards not picked are other cards and other ones are alike.
#[test]
fn an_opponents_pick_from_hand_survives_a_deal_for_the_caster() {
    let sideboards: [&Decklist; 2] = [&[]; 2];
    let t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &PEEK_CARDS,
        &[PEEK_DECK; 2],
        &sideboards,
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 2, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    let put = |s: &mut State<Large>, player, name: &str, zone| {
        let library = s.zone(ZoneKey::Of(player, Zone::Library));
        let slot = crate::fixture_slots(library)
            .find(|&slot| s.definition_name(&t, slot) == name)
            .unwrap();
        s.board().place(slot, zone).unwrap();
        slot
    };
    let source = put(&mut s, Seat::P0, PEEK.name, Zone::Battlefield);
    put(&mut s, Seat::P1, LAND.name, Zone::Hand);
    put(&mut s, Seat::P1, LAND.name, Zone::Hand);
    let prize = put(&mut s, Seat::P1, PRIZE.name, Zone::Hand);
    crate::facade::rederive(&mut s, &t).unwrap();
    let mut g = Table {
        t,
        s,
        x: Scratch::recording(),
    };
    g.decide();
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    while g.decide().candidates.option(Choice(0)) == Some(Opt::Pass) {
        g.pick(Opt::Pass);
    }
    let d = g.decide();
    let choice = (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.object(c) == Some(prize))
        .expect("the prize is offered");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, choice);
    let offered: Vec<_> = g.decide().candidates.options().collect();
    let observation = vellum_kernel::Observation::new(&g.s, Seat::P0);
    let mut rng = SplitMix64::new(17);
    for _ in 0..60 {
        let mut world = observation.determinize(&g.t, &mut rng);
        let mut x = Scratch::recording();
        let Step::Decide(d) = next(&mut world, &g.t, &mut x, &mut Replay) else {
            panic!("no question is open");
        };
        assert_eq!(d.candidates.options().collect::<Vec<_>>(), offered);
        // Answering replays the resolution from the answers it recorded.
        let cast = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) != Some(Opt::Pass))
            .expect("the prize may be cast");
        apply(&mut world, &g.t, &mut x, &mut Replay, cast);
        next(&mut world, &g.t, &mut x, &mut Replay);
        assert_eq!(world.object(prize).zone(), Zone::Stack);
    }
}
