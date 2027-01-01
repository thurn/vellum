//! Rolling a die ([CR 706]): the result, the row of a results table it runs, the result read
//! as an amount, a row that asks a choice, and a recorded roll replayed.
//!
//! [CR 706]: https://yawgatog.com/resources/magic-rules/#R706

use vellum_card::prelude::*;

mod changed;
mod groups;
mod history;
mod maxima;
mod payment;
mod rerolls;
mod stored;
mod tables;

use self::changed::{CHANGER, EXCHANGER};
use self::groups::{
    ASSIGNER, EVERYONE, HIGHEST, MODIFIED_READER, NO_DICE, PAIR_READER, SUMMED, TOP_ROLLERS,
};
use self::history::{BELOW_ZERO, FIFTH, REPEAT, SIXES};
use self::maxima::MAXIMA;
use self::payment::{GROWER, PRICED};
use self::rerolls::{MANY_FACES, REROLLER, SHEET};
use self::stored::STORER;
use self::tables::{ADDED, EMPTY_POOL, KEEPER, ROLLS_THEN_DRAWS};
use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::chance::{Chance, Random};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Event, Reason};
use crate::facade::state::{Pending, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Large, Opt, Profile, Replay, Scratch, Step, apply, next,
};

/// "{0}: Roll a d20. 1—9 | You gain 1 life. 10—20 | You gain 2 life."
static TABLE: CardDef = card(
    "Test Table Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_d(
            20,
            &[
                row(1, 9, &[gain_life(you(), 1)]),
                row(10, 20, &[gain_life(you(), 2)]),
            ],
        ))])],
);

/// "{0}: Roll a d6. 1—3 | You gain 1 life. 4+ | You gain life equal to the result."
static OPEN_ENDED: CardDef = card(
    "Test Open Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_d(
            6,
            &[
                row(1, 3, &[gain_life(you(), 1)]),
                row_up(
                    4,
                    &[Effect::GainLife {
                        player: you(),
                        amount: Amount::ThatMany,
                    }],
                ),
            ],
        ))])],
);

/// "{0}: Roll a d20. You gain life equal to the result.", as Ancient Copper Dragon's Treasures
/// count it: a roll with no table, whose result the next instruction reads.
static AMOUNT: CardDef = card(
    "Test Amount Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::roll_d(20, &[]),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))])],
);

/// Arcane Investigator's ability at {0}: "{0}: Roll a d20. 1—9 | Draw a card. 10—20 | Look at
/// the top three cards of your library. Put one of them into your hand and the rest on the
/// bottom of your library in any order."
const SEARCH: Ability = Ability::activated(Cost::NONE).effect(&Effect::roll_d(
    20,
    &[
        row(1, 9, &[draw(you(), 1)]),
        row(
            10,
            20,
            &[dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)],
        ),
    ],
));

const SEARCHER_FACE: Face = Face::EMPTY
    .cost(ManaCost::NONE)
    .types(Types::CREATURE)
    .power_toughness(2, 1)
    .abilities(&[SEARCH]);

/// The searcher, with its flavor word: "Search the Room — {0}: ...".
static SEARCHER: CardDef = card(
    "Test Room Searcher",
    &[SEARCHER_FACE.flavor_words(&[FlavorWord::new(0, "Search the Room")])],
);

/// The searcher without its flavor word.
static PLAIN_SEARCHER: CardDef = card("Test Plain Searcher", &[SEARCHER_FACE]);

/// "{0}: Roll a d20 and subtract 5. If the result is 0 or less, you gain 1 life. 1—9 | You gain
/// 2 life. 10—20 | You gain 3 life."
static MINUS: CardDef = card(
    "Test Minus Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(
            &[Ability::activated(Cost::NONE).effect(&Effect::roll_d_minus(
                20,
                &Amount::Fixed(5),
                &[gain_life(you(), 1)],
                &[
                    row(1, 9, &[gain_life(you(), 2)]),
                    row(10, 20, &[gain_life(you(), 3)]),
                ],
            ))],
        )],
);

/// "{0}: Roll a d20. 1—14 | You gain 1 life. 15—20 | You gain 1 life. You may roll again."
static AGAIN: CardDef = card(
    "Test Again Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_d(
            20,
            &[
                row(1, 14, &[gain_life(you(), 1)]),
                row(
                    15,
                    20,
                    &[gain_life(you(), 1), may(you(), &Effect::RollAgain)],
                ),
            ],
        ))])],
);

/// "If you would roll one or more dice, instead roll that many dice plus one and ignore the
/// lowest roll."
static ADVANTAGE: CardDef = card(
    "Test Advantage",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::replacing(&Replacement::roll_die_advantage(
            Players::You,
        ))])],
);

/// "Whenever you roll one or more dice, you gain 10 life. If any of those results was 10 or
/// higher, you gain 100 life. When you roll a natural 20, you gain 200 life."
static WATCHER: CardDef = card(
    "Test Roll Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::rolled_dice(Players::You)).effect(&sequence(&[
                gain_life(you(), 10),
                if_then(Condition::RolledAtLeast(10), &gain_life(you(), 100)),
            ])),
            Ability::triggered(&Trigger::rolled_natural(Players::You, 20))
                .effect(&gain_life(you(), 200)),
        ])],
);

/// "{0}: Roll forty six-sided dice. For each odd result, you may gain 1 life. For each even
/// result, you gain 1 life."
static SEVERAL: CardDef = card(
    "Test Several Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_dice(
            &Amount::Fixed(40),
            6,
            &[
                each_odd(&[may(
                    you(),
                    &Effect::GainLife {
                        player: you(),
                        amount: Amount::ThatMany,
                    },
                )]),
                each_even(&[Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                }]),
            ],
        ))])],
);

/// "Whenever you roll a 4 or higher, you gain 1 life. If you rolled 6 or higher, you gain 10 life
/// instead."
static THRESHOLD: CardDef = card(
    "Test Threshold Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::rolled_at_least(Players::You, 4)).effect(&Effect::If {
                condition: Condition::RolledAtLeast(6),
                then: &gain_life(you(), 10),
                otherwise: Some(&gain_life(you(), 1)),
            }),
        ])],
);

/// "{0}: Roll X six-sided dice, where X is the number of artifacts you control. If you rolled 6 exactly two times, you gain 5 life."
static EXACT: CardDef = card(
    "Test Exact Roller",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_dice(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            6,
            &[rolled_exactly(6, 2, &[gain_life(you(), 5)])],
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TABLE,
    &OPEN_ENDED,
    &AMOUNT,
    &SEARCHER,
    &PLAIN_SEARCHER,
    &MINUS,
    &AGAIN,
    &ADVANTAGE,
    &WATCHER,
    &SEVERAL,
    &THRESHOLD,
    &EXACT,
    &SUMMED,
    &HIGHEST,
    &NO_DICE,
    &EVERYONE,
    &TOP_ROLLERS,
    &ADDED,
    &EMPTY_POOL,
    &KEEPER,
    &ROLLS_THEN_DRAWS,
    &ASSIGNER,
    &PAIR_READER,
    &MODIFIED_READER,
    &PRICED,
    &GROWER,
    &MAXIMA,
    &BELOW_ZERO,
    &SIXES,
    &FIFTH,
    &REPEAT,
    &CHANGER,
    &STORER,
    &REROLLER,
    &SHEET,
    &MANY_FACES,
    &EXCHANGER,
]);
const DECK: &[(u8, &str)] = &[
    (30, LAND.name),
    (1, TABLE.name),
    (1, OPEN_ENDED.name),
    (1, AMOUNT.name),
    (1, SEARCHER.name),
    (1, PLAIN_SEARCHER.name),
    (1, MINUS.name),
    (1, AGAIN.name),
    (3, ADVANTAGE.name),
    (1, WATCHER.name),
    (1, SEVERAL.name),
    (1, THRESHOLD.name),
    (4, EXACT.name),
    (1, SUMMED.name),
    (1, PAIR_READER.name),
    (1, MODIFIED_READER.name),
    (1, HIGHEST.name),
    (1, NO_DICE.name),
    (1, EVERYONE.name),
    (1, TOP_ROLLERS.name),
    (1, ADDED.name),
    (1, EMPTY_POOL.name),
    (1, KEEPER.name),
    (1, ROLLS_THEN_DRAWS.name),
    (1, ASSIGNER.name),
    (1, PRICED.name),
    (1, GROWER.name),
    (2, MAXIMA.name),
    (1, BELOW_ZERO.name),
    (1, SIXES.name),
    (1, FIFTH.name),
    (1, REPEAT.name),
    (1, CHANGER.name),
    (1, STORER.name),
    (2, REROLLER.name),
    (1, SHEET.name),
    (1, MANY_FACES.name),
    (1, EXCHANGER.name),
];

/// A game whose events are kept, with `name` on the battlefield and the next die rolls
/// coming up `rolls`.
fn game(name: &str, rolls: &[u8]) -> (Game, Slot) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.x = Scratch::recording();
    game.x
        .events
        .set_chance(Some(Chance::default().with_rolls(rolls)));
    let roller = game.give(game.me, name, Zone::Battlefield);
    // Three different cards on top, so that a look at three asks which to take.
    for top in [TABLE.name, OPEN_ENDED.name, AMOUNT.name] {
        if top != name {
            game.on_top(game.me, top);
        }
    }
    game.on_top(game.me, LAND.name);
    (game, roller)
}

/// Activates the roller's ability and lets it resolve.
fn roll(game: &mut Game, roller: Slot) {
    game.pick(Opt::Activate {
        slot: roller,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();
}

fn hand_size(game: &Game) -> u32 {
    game.s.zone(ZoneKey::Of(game.me, Zone::Hand)).count()
}

fn life(game: &Game) -> i64 {
    vellum_kernel::Number::to_i64(game.s.player(game.me).life())
}

/// The die rolls among the events kept since the last call.
fn rolled(game: &mut Game) -> Vec<(u8, i64)> {
    game.x
        .events
        .drain()
        .filter_map(|e| match e {
            Event::DieRolled { sides, result, .. } => Some((sides, result)),
            _ => None,
        })
        .collect()
}

/// CR 706.3a: "Each one means 'If the result was in this range, [effect].'" Each end of each
/// row runs that row, and only it.
#[test]
fn each_end_of_each_row_runs_that_row() {
    for (result, gained) in [(1, 1), (9, 1), (10, 2), (20, 2)] {
        let (mut game, roller) = game(TABLE.name, &[result]);
        let before = life(&game);
        roll(&mut game, roller);
        assert_eq!(life(&game) - before, gained, "a roll of {result}");
        assert_eq!(rolled(&mut game), [(20, result.into())]);
    }
}

/// CR 706.3a: a row's possible results can be "a range with a single endpoint in the form"
/// "N+". The row's instruction reads the result as its amount.
#[test]
fn an_open_ended_row_runs_from_its_start_and_reads_the_result() {
    for (result, gained) in [(3, 1), (4, 4), (6, 6)] {
        let (mut game, roller) = game(OPEN_ENDED.name, &[result]);
        let before = life(&game);
        roll(&mut game, roller);
        assert_eq!(life(&game) - before, gained, "a roll of {result}");
    }
}

/// A roll with no table: the instruction after it reads the result as an amount.
#[test]
fn the_result_is_an_amount() {
    let (mut game, roller) = game(AMOUNT.name, &[14]);
    let before = life(&game);
    roll(&mut game, roller);
    assert_eq!(life(&game) - before, 14);
}

/// CR 706.1a: "the die must have N equally likely outcomes, numbered from 1 to N." With no
/// result fixed, the game's randomness rolls every face of a d20 and no other number.
#[test]
fn an_unfixed_roll_comes_up_each_face() {
    let mut seen = [false; 21];
    let (mut game, roller) = game(AMOUNT.name, &[]);
    for _ in 0..200 {
        roll(&mut game, roller);
        for (sides, result) in rolled(&mut game) {
            assert_eq!(sides, 20);
            assert!((1..=20).contains(&result), "{result}");
            seen[usize::try_from(result).expect("a face")] = true;
        }
    }
    assert!(seen[1..].iter().all(|&s| s), "{seen:?}");
}

/// Answers the open decisions with their first answer until a player has priority again,
/// returning how many asked which of the three looked-at cards to take.
fn finish_looking(game: &mut Game) -> usize {
    let mut takes = 0;
    loop {
        let d = game.current();
        if d.kind == DecisionKind::Priority {
            return takes;
        }
        if d.len() == 3 {
            takes += 1;
        }
        game.choose(Choice(0));
    }
}

/// CR 706.3b: the roll and its table "are all part of one ability". A row whose instruction
/// asks a choice pauses the resolution and runs it again once answered: the roll is made
/// once, its result holds through the question, and the question is asked once.
#[test]
fn a_row_that_asks_is_asked_once_and_rolls_once() {
    let (mut game, roller) = game(SEARCHER.name, &[15]);
    let hand = hand_size(&game);
    roll(&mut game, roller);
    assert_eq!(finish_looking(&mut game), 1, "the take is asked once");
    assert_eq!(hand_size(&game), hand + 1);
    assert_eq!(rolled(&mut game), [(20, 15)]);
}

/// A save records each roll's result, and a replay of it rolls the same, whatever the game's
/// own randomness would draw, through a row that pauses at a question.
#[test]
fn a_recorded_roll_replays() {
    let (mut live, roller) = game(SEARCHER.name, &[]);
    live.x.events.set_chance(Some(Chance::default()));
    roll(&mut live, roller);
    let paused = live.x.events.chance.as_deref().unwrap().clone().take();
    finish_looking(&mut live);
    // Only the rolls: which cards each player saw is a matter of the row that ran.
    let record: Vec<Random> = (live.x.events.take_chance().unwrap().take())
        .into_iter()
        .filter(|r| matches!(r, Random::Roll { .. }))
        .collect();
    let [Random::Roll { result, .. }] = record[..] else {
        panic!("one roll recorded: {record:?}");
    };
    assert!(result >= 10, "the game's seed rolls the row that asks");
    assert!(
        paused.iter().any(|r| matches!(r, Random::Roll { .. })),
        "a roll is recorded as it is made, before the question it leads to"
    );
    // The other row, to show the record and not the randomness decides.
    let other = if result < 10 { 15 } else { 4 };
    let altered: Vec<Random> = record
        .iter()
        .map(|&r| match r {
            Random::Roll { player, sides, .. } => Random::Roll {
                player,
                sides,
                result: other,
            },
            r => r,
        })
        .collect();
    for (record, expected) in [(record, result), (altered, other)] {
        let (mut replay, roller) = game(SEARCHER.name, &[]);
        let mut chance = Chance::default();
        chance.replay(record);
        replay.x.events.set_chance(Some(chance));
        roll(&mut replay, roller);
        finish_looking(&mut replay);
        assert_eq!(rolled(&mut replay), [(20, expected.into())]);
        let mut chance = replay.x.events.take_chance().unwrap();
        // The record holds only the rolls, so the cards the game shows are its own.
        let mismatch = chance.take_mismatch();
        assert!(
            !mismatch.is_some_and(|m| matches!(m.happened, Random::Roll { .. })),
            "{mismatch:?}"
        );
        assert_eq!(
            chance.next_recorded(),
            None,
            "the record's roll was taken once"
        );
    }
}

/// CR 207.2d: flavor words "have no special rules meaning". The searcher with its flavor word
/// plays as the one without.
#[test]
fn a_flavor_word_changes_nothing() {
    for result in [4, 15] {
        let hands: Vec<u32> = [SEARCHER.name, PLAIN_SEARCHER.name]
            .into_iter()
            .map(|name| {
                let (mut game, roller) = game(name, &[result]);
                roll(&mut game, roller);
                finish_looking(&mut game);
                hand_size(&game)
            })
            .collect();
        assert_eq!(hands[0], hands[1], "a roll of {result}");
    }
}

/// CR 706.2: "After considering all applicable modifiers, the final number is the result of the
/// die roll." The result after the subtraction picks the row, and 0 or less picks none. The event
/// keeps a result below 0 as it is.
#[test]
fn a_subtraction_picks_the_row_or_none() {
    for (natural, result, gained) in [(1, -4, 1), (5, 0, 1), (6, 1, 2), (14, 9, 2), (15, 10, 3)] {
        let (mut game, roller) = game(MINUS.name, &[natural]);
        let before = life(&game);
        roll(&mut game, roller);
        assert_eq!(life(&game) - before, gained, "a natural {natural}");
        assert_eq!(rolled(&mut game), [(20, result)]);
    }
}

/// CR 706.6: each effect adds a die, the lowest rolls are ignored, and an ignored roll "is
/// considered to have never happened". An opponent's effect adds none.
#[test]
fn each_advantage_adds_a_die_and_only_the_highest_counts() {
    for (mine, theirs, rolls, kept) in [
        (1, 0, &[4, 15][..], 15),
        (1, 0, &[15, 4], 15),
        (2, 0, &[3, 12, 8], 12),
        (0, 2, &[3, 12, 8], 3),
    ] {
        let (mut game, roller) = game(TABLE.name, rolls);
        for _ in 0..mine {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        for _ in 0..theirs {
            game.give(game.them, ADVANTAGE.name, Zone::Battlefield);
        }
        roll(&mut game, roller);
        assert_eq!(rolled(&mut game), [(20, kept)], "{rolls:?}");
    }
}

/// CR 706.6: "No abilities trigger because of the ignored roll". Two dice are one roll for
/// "whenever you roll one or more dice", which reads the result, while "a natural 20" reads the
/// die before the subtraction.
#[test]
fn a_roll_triggers_once_and_reads_the_result_or_the_die() {
    for (roller_name, advantage, rolls, gained) in [
        (TABLE.name, false, &[9][..], 1 + 10),
        (TABLE.name, false, &[10], 2 + 110),
        (TABLE.name, true, &[20, 1], 2 + 110 + 200),
        (MINUS.name, false, &[14], 2 + 10),
        (MINUS.name, false, &[20], 3 + 110 + 200),
    ] {
        let (mut game, roller) = game(roller_name, rolls);
        game.give(game.me, WATCHER.name, Zone::Battlefield);
        if advantage {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        let before = life(&game);
        roll(&mut game, roller);
        settle_triggers(&mut game);
        assert_eq!(life(&game) - before, gained, "{roller_name} {rolls:?}");
    }
}

/// Orders and resolves the triggered abilities a roll left waiting.
fn settle_triggers(game: &mut Game) {
    for _ in 0..8 {
        if game.current().kind == DecisionKind::Priority {
            if game.s.stack().is_empty() {
                return;
            }
            game.pass_both();
        } else {
            game.choose(Choice(0));
        }
    }
    panic!("the triggers are still on the stack");
}

/// CR 706.3c: "This additional roll uses the same kind of and number of dice originally called
/// for, including any applicable modifiers." Each roll is an event of its own.
#[test]
fn roll_again_repeats_the_roll_while_its_player_agrees() {
    for (rolls, answers, events) in [
        (&[14][..], &[][..], &[(20, 14)][..]),
        (&[15, 14], &[true], &[(20, 15), (20, 14)]),
        (&[15, 14], &[false], &[(20, 15)]),
        (&[15, 20, 3], &[true, true], &[(20, 15), (20, 20), (20, 3)]),
        (&[15, 20, 3], &[true, false], &[(20, 15), (20, 20)]),
    ] {
        let (mut game, roller) = game(AGAIN.name, rolls);
        let before = life(&game);
        roll(&mut game, roller);
        for &yes in answers {
            assert_ne!(game.current().kind, DecisionKind::Priority, "{rolls:?}");
            game.pick(if yes { Opt::Yes } else { Opt::No });
        }
        assert_eq!(game.current().kind, DecisionKind::Priority, "{rolls:?}");
        assert_eq!(rolled(&mut game), events);
        assert_eq!(life(&game) - before, i64::try_from(events.len()).unwrap());
    }
}

/// A roll's ignored dice take no room of their own in what the game remembers of a paused
/// resolution, so a player with two of the abilities can roll again many times over.
#[test]
fn a_long_chain_of_rolls_with_advantage_stays_in_play() {
    const ROLLS: usize = 12;
    let (mut game, roller) = game(AGAIN.name, &[20; 3 * ROLLS]);
    for _ in 0..2 {
        game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
    }
    let before = life(&game);
    roll(&mut game, roller);
    for _ in 1..ROLLS {
        game.pick(Opt::Yes);
    }
    game.pick(Opt::No);
    assert_eq!(life(&game) - before, 12);
    assert_eq!(rolled(&mut game).len(), ROLLS);
}

/// Each roll and each answer takes an entry of what the game remembers of a paused resolution, and a
/// `Small` game has 32. One that widens as it runs out plays on, with the rolls and answers it had.
#[test]
fn a_chain_of_rolls_goes_on_past_the_entries_of_a_small_game() {
    const ROLLS: usize = 20;
    const IN_SMALL: usize = 16;
    let (mut game, roller) = game(AGAIN.name, &[20; IN_SMALL]);
    let before = life(&game);
    roll(&mut game, roller);
    for _ in 1..IN_SMALL {
        game.pick(Opt::Yes);
    }
    let mut large = game.s.widen();
    let mut x = Scratch::<Large>::recording();
    x.events
        .set_chance(Some(Chance::default().with_rolls(&[20; ROLLS - IN_SMALL])));
    for answered in IN_SMALL..=ROLLS {
        let Step::Decide(d) = next(&mut large, &game.t, &mut x, &mut Replay) else {
            panic!("the game ended after {answered} rolls");
        };
        let wanted = if answered < ROLLS { Opt::Yes } else { Opt::No };
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(wanted))
            .expect("the player may roll again");
        apply(&mut large, &game.t, &mut x, &mut Replay, choice);
    }
    assert_eq!(large.outcome(), None);
    assert_eq!(*large.pending(), Pending::None);
    let after = vellum_kernel::Number::to_i64(large.player(game.me).life());
    assert_eq!(after - before, 20);
    let rolls = (x.events.drain()).filter(|e| matches!(e, Event::DieRolled { .. }));
    assert_eq!(rolls.count(), ROLLS);
}

/// More dice than a paused resolution has random entries for: the resolution stops to ask about
/// the odd results, and runs again with the same dice. Forty dice are one roll to "one or more
/// dice".
#[test]
fn many_dice_keep_their_results_across_a_question() {
    let rolls: Vec<u8> = (0..40).map(|i| 1 + u8::from(i % 4 == 0)).collect();
    let (mut game, roller) = game(SEVERAL.name, &rolls);
    game.give(game.me, WATCHER.name, Zone::Battlefield);
    let before = life(&game);
    roll(&mut game, roller);
    game.pick(Opt::Yes);
    settle_triggers(&mut game);
    assert_eq!(life(&game) - before, 30 + 10 + 10);
    assert_eq!(rolled(&mut game).len(), 40);
}

/// "If you rolled 6 exactly two times" counts the dice of one roll: not one six, nor three, nor
/// two over two rolls, and an ignored die never happened (see CR 706.6).
#[test]
fn an_exact_count_reads_the_kept_dice_of_one_roll() {
    for (dice, advantage, rolls, gained) in [
        (2, false, &[6, 5][..], 0),
        (2, false, &[6, 6], 5),
        (3, false, &[6, 1, 6], 5),
        (3, false, &[6, 6, 6], 0),
        (2, true, &[6, 6, 6], 5),
        (2, true, &[6, 1, 6], 5),
    ] {
        let (mut game, roller) = game(EXACT.name, rolls);
        for _ in 1..dice {
            game.give(game.me, EXACT.name, Zone::Battlefield);
        }
        if advantage {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        let before = life(&game);
        roll(&mut game, roller);
        assert_eq!(life(&game) - before, gained, "{rolls:?}");
        assert_eq!(rolled(&mut game).len(), dice);
    }
    let (mut game, roller) = game(EXACT.name, &[6, 6]);
    let before = life(&game);
    roll(&mut game, roller);
    roll(&mut game, roller);
    assert_eq!(life(&game), before);
}

/// The dice are counted as the ability resolves. With none to roll, nobody rolled, so nothing
/// happens and nothing triggers.
#[test]
fn no_dice_are_no_roll() {
    let (mut game, roller) = game(EXACT.name, &[6]);
    game.give(game.me, THRESHOLD.name, Zone::Battlefield);
    game.give(game.me, WATCHER.name, Zone::Battlefield);
    let before = life(&game);
    game.pick(Opt::Activate {
        slot: roller,
        ability: ObjectAbility::own(0),
    });
    event::move_one(
        &mut game.s,
        &game.t,
        &mut game.x.events,
        roller,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
    game.pass_both();
    assert_eq!(life(&game), before);
    assert_eq!(rolled(&mut game), []);
    assert!(game.s.stack().is_empty());
}

/// "Whenever you roll a 4 or higher" hears each kept die by itself, on a die of any size, and
/// reads the result after the modifiers (see CR 706.2).
#[test]
fn a_threshold_hears_each_die_whose_result_reaches_it() {
    for (roller_name, dice, advantage, rolls, gained) in [
        (EXACT.name, 3, false, &[3, 4, 5][..], 2),
        (EXACT.name, 3, false, &[1, 2, 3], 0),
        (EXACT.name, 3, false, &[6, 4, 6], 21 + 5),
        (EXACT.name, 1, true, &[4, 5], 1),
        (TABLE.name, 1, false, &[20], 2 + 10),
        (MINUS.name, 1, false, &[8], 2),
        (MINUS.name, 1, false, &[9], 2 + 1),
    ] {
        let (mut game, roller) = game(roller_name, rolls);
        for _ in 1..dice {
            game.give(game.me, EXACT.name, Zone::Battlefield);
        }
        game.give(game.me, THRESHOLD.name, Zone::Battlefield);
        if advantage {
            game.give(game.me, ADVANTAGE.name, Zone::Battlefield);
        }
        let before = life(&game);
        roll(&mut game, roller);
        settle_triggers(&mut game);
        assert_eq!(life(&game) - before, gained, "{roller_name} {rolls:?}");
    }
}
