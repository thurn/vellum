//! Flipping coins ([CR 705]): the trigger on a flip won, once for each, and an instruction that has
//! its controller choose how many coins to flip.
//!
//! [CR 705]: https://yawgatog.com/resources/magic-rules/#R705

use vellum_card::prelude::*;

use vellum_card::Purpose;

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::chance::{Chance, Random};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Event;
use crate::facade::state::{Pending, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Large, Opt, Profile, Replay, Scratch, Step, apply, next,
};

/// "Choose a number between 1 and 5. Flip that many coins. For each flip you win, draw a card. For
/// each flip you lose, it deals 2 damage to you. If you won five flips this way, you gain 100
/// life and may cast spells from your hand this turn without paying their mana costs."
static FLIPS: Effect = Effect::flip_coins(&CoinFlips {
    min: 1,
    max: 5,
    faces_only: false,
    per_win: &Effect::Draw {
        player: you(),
        count: Amount::ThatMany,
    },
    per_lose: &Effect::DealDamage {
        to: Recipients::Players(you()),
        amount: Amount::Times(2, &Amount::ThatMany),
    },
    if_all_won: Some((
        5,
        &sequence(&[
            gain_life(you(), 100),
            change_rule(&FREE_SPELLS, Duration::EndOfTurn),
        ]),
    )),
});

static FREE_SPELLS: RuleChange =
    RuleChange::cast_without_paying(Players::You, Filter::Any, Some(Zone::Hand));

/// A creature for {9}, which no test here has the mana for.
static COSTLY: CardDef = card(
    "Test Costly Creature",
    &[Face::EMPTY
        .cost(mana("{9}"))
        .types(Types::CREATURE)
        .power_toughness(9, 9)],
);

/// "{0}: " and then [`FLIPS`].
static FLIPPER: CardDef = card(
    "Test Coin Flipper",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&FLIPS)])],
);

/// "{0}: Flip a coin."
static ONE_COIN: CardDef = card(
    "Test One Coin",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&flip_coin(you()))])],
);

/// "Whenever you win a coin flip, you gain 10 life."
static WATCHER: CardDef = card(
    "Test Flip Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::wins_coin_flip(Players::You))
            .effect(&gain_life(you(), 10))])],
);

/// "{0}: Flip three coins. For each flip you win, draw a card."
static THREE_COINS: CardDef = card(
    "Test Three Coins",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::flip_coins(
            &CoinFlips::exactly(
                3,
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ))])],
);

/// "{0}: Flip three coins. Draw a card for each coin that comes up heads."
static COUNT_HEADS: CardDef = card(
    "Test Count Heads",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::flip_coins(
            &CoinFlips::count_heads(
                3,
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ))])],
);

/// "As this creature enters, flip a coin. If the coin comes up heads, this creature enters as a 5/2
/// creature with haste. If it comes up tails, this creature enters as a 2/5 creature with defender."
static TWO_FORMS: CardDef = card(
    "Test Two Forms",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(0, 0)
        .excepts(&[
            CopyException(&[
                CopyChange::PowerToughness(5, 2),
                CopyChange::AddKeywords(Keywords::HASTE),
            ]),
            CopyException(&[
                CopyChange::PowerToughness(2, 5),
                CopyChange::AddKeywords(Keywords::DEFENDER),
            ]),
        ])
        .abilities(&[Ability::replacing(&Replacement::enters_as_flipped_form(&[
            ExceptIx::new(0),
            ExceptIx::new(1),
        ]))])],
);

/// "If you would flip a coin, instead flip two coins and ignore one."
static DOUBLER: CardDef = card(
    "Test Coin Doubler",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::replacing(&Replacement::flips_two_ignoring_one(
            Players::You,
        ))])],
);

/// "{0}: Flip a coin until you lose a flip. Draw a card for each flip you won."
static UNTIL_LOSS: CardDef = card(
    "Test Flip Until Loss",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::FlipUntilLoss),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ]))])],
);

/// "{0}: Flip a coin for each opponent you have. For each flip you win, draw a card. For each flip
/// you lose, this creature deals 3 damage to that player."
static PER_OPPONENT: CardDef = card(
    "Test Coin Per Opponent",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::flip_for_opponents(
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
                &Effect::DealDamage {
                    to: Recipients::Players(Players::Unpaid),
                    amount: Amount::Fixed(3),
                },
            )),
        ])],
);

/// "{0}: Flip forty coins. For each flip you win, you gain 1 life."
static FORTY_COINS: CardDef = card(
    "Test Forty Coins",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::flip_coins(
            &CoinFlips::exactly(
                40,
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &PER_OPPONENT,
    &DOUBLER,
    &UNTIL_LOSS,
    &LAND,
    &TWO_FORMS,
    &COSTLY,
    &FLIPPER,
    &ONE_COIN,
    &THREE_COINS,
    &FORTY_COINS,
    &COUNT_HEADS,
    &WATCHER,
]);
const DECK: &[(u8, &str)] = &[
    (30, LAND.name),
    (1, TWO_FORMS.name),
    (3, DOUBLER.name),
    (1, UNTIL_LOSS.name),
    (1, COSTLY.name),
    (1, FLIPPER.name),
    (1, ONE_COIN.name),
    (1, THREE_COINS.name),
    (1, FORTY_COINS.name),
    (1, COUNT_HEADS.name),
    (3, WATCHER.name),
    (1, PER_OPPONENT.name),
];

/// A game whose events are kept, with `name` on the battlefield and the next coins falling as
/// `flips` says, won or lost.
fn game(name: &str, flips: &[bool]) -> (Game, Slot) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = game.me;
    game.x = Scratch::recording();
    let mut chance = Chance::default();
    chance.replay(flips.iter().map(|&won| Random::Flip { player: me, won }));
    game.x.events.set_chance(Some(chance));
    let flipper = game.give(me, name, Zone::Battlefield);
    (game, flipper)
}

/// Activates the flipper's ability and lets it resolve, or come to its question.
fn activate(game: &mut Game, flipper: Slot) {
    game.pick(Opt::Activate {
        slot: flipper,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();
}

/// Chooses to flip `n` coins of the one to five offered.
fn choose_coins(game: &mut Game, n: u16) {
    let d = game.current();
    assert_eq!(
        (d.kind, d.len()),
        (DecisionKind::Mode, 5),
        "1 to 5 are offered"
    );
    game.choose(Choice(n - 1));
}

fn hand_size(game: &Game) -> u32 {
    game.s.zone(ZoneKey::Of(game.me, Zone::Hand)).count()
}

fn life(game: &Game) -> i64 {
    vellum_kernel::Number::to_i64(game.s.player(game.me).life())
}

/// Orders and resolves the triggered abilities the flips left waiting.
fn settle_triggers(game: &mut Game) {
    for _ in 0..12 {
        if game.current().kind == DecisionKind::Priority {
            if game.s.stack().is_empty() {
                return;
            }
            game.pass_both();
        } else {
            game.choose(Choice(0));
        }
    }
    panic!("the triggered abilities did not finish resolving");
}

/// Whether each flip among the events kept since the last call was won, or came up heads where
/// nobody wins it, and each damage dealt.
fn happened(game: &mut Game) -> (Vec<bool>, Vec<i64>) {
    let (mut flips, mut damage) = (Vec::new(), Vec::new());
    for event in game.x.events.drain() {
        if let Event::CoinFlip { won, .. } = event {
            flips.push(won);
        } else if let Event::CoinFace { heads, .. } = event {
            flips.push(heads);
        } else if let Event::Damage { amount, .. } = event {
            damage.push(vellum_kernel::Number::to_i64(amount));
        }
    }
    (flips, damage)
}

/// The player flips as many coins as they chose, draws for each flip won, and takes the damage of
/// every flip lost at once: one source dealing damage to one player is one event. Winning them all
/// does the last part only when that was five flips.
#[test]
fn the_chosen_number_of_coins_is_flipped_and_each_result_counted() {
    for (flips, drawn, dealt, gained) in [
        (&[true][..], 1, &[][..], 0),
        (&[false], 0, &[2], 0),
        (&[false, true, false, false], 1, &[6], 0),
        (&[true, true, true, true], 4, &[], 0),
        (&[true, true, true, true, true], 5, &[], 100),
        (&[true, true, false, true, true], 4, &[2], 0),
    ] {
        let (mut game, flipper) = game(FLIPPER.name, flips);
        let (hand, before) = (hand_size(&game), life(&game));
        activate(&mut game, flipper);
        choose_coins(&mut game, u16::try_from(flips.len()).unwrap());
        assert_eq!(hand_size(&game), hand + drawn, "{flips:?}");
        let lost: i64 = dealt.iter().sum();
        assert_eq!(life(&game) - before, gained - lost, "{flips:?}");
        assert_eq!(happened(&mut game), (flips.to_vec(), dealt.to_vec()));
    }
}

/// Three flips won are three events, and one lost is none (see [CR 603.2c]): "An ability triggers
/// only once each time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[test]
fn each_flip_won_triggers_once() {
    let (mut game, flipper) = game(FLIPPER.name, &[true, false, true, true]);
    game.give(game.me, WATCHER.name, Zone::Battlefield);
    let before = life(&game);
    activate(&mut game, flipper);
    choose_coins(&mut game, 4);
    settle_triggers(&mut game);
    assert_eq!(life(&game) - before, 30 - 2);
}

/// The instruction that flips one coin triggers it as well, and only the ability of the player who
/// won the flip.
#[test]
fn a_flip_of_one_coin_triggers_only_for_the_winner() {
    for (won, mine, gained) in [(true, true, 10), (false, true, 0), (true, false, 0)] {
        let (mut game, flipper) = game(ONE_COIN.name, &[won]);
        let owner = if mine { game.me } else { game.them };
        game.give(owner, WATCHER.name, Zone::Battlefield);
        let before = (life(&game), game.s.player(game.them).life());
        activate(&mut game, flipper);
        settle_triggers(&mut game);
        assert_eq!(life(&game) - before.0, gained, "won {won}, mine {mine}");
        assert_eq!(game.s.player(game.them).life(), before.1);
    }
}

/// A flip won draws and costs the opponent nothing; a flip lost damages that opponent and draws
/// nothing. The controller wins or loses it, so a watcher of flips won sees only the first.
#[test]
fn a_coin_for_an_opponent_draws_or_damages() {
    for (won, drawn, lost) in [(true, 1, 0), (false, 0, 3)] {
        let (mut game, flipper) = game(PER_OPPONENT.name, &[won]);
        let theirs = vellum_kernel::Number::to_i64(game.s.player(game.them).life());
        let (hand, mine) = (hand_size(&game), life(&game));
        activate(&mut game, flipper);
        assert_eq!(hand_size(&game), hand + drawn, "won: {won}");
        assert_eq!(life(&game), mine);
        assert_eq!(
            theirs - vellum_kernel::Number::to_i64(game.s.player(game.them).life()),
            lost,
            "won: {won}"
        );
    }
}

/// "Flip three coins" asks nobody for a number, and does what it says once for each flip won.
#[test]
fn a_fixed_number_of_coins_is_flipped_without_a_question() {
    for (flips, drawn) in [([true, false, true], 2), ([false; 3], 0), ([true; 3], 3)] {
        let (mut game, flipper) = game(THREE_COINS.name, &flips);
        let before = (hand_size(&game), life(&game));
        activate(&mut game, flipper);
        assert_ne!(
            game.current().kind,
            DecisionKind::Mode,
            "no number is asked"
        );
        assert_eq!(happened(&mut game).0, flips);
        assert_eq!(hand_size(&game) - before.0, drawn, "{flips:?}");
        assert_eq!(life(&game), before.1);
    }
}

/// The two heads each draw a card without triggering the ability that watches for wins.
#[test]
fn counting_heads_does_not_win_flips() {
    let flips = [true, false, true];
    let (mut game, flipper) = game(COUNT_HEADS.name, &flips);
    game.give(game.me, WATCHER.name, Zone::Battlefield);
    let (hand, before) = (hand_size(&game), life(&game));
    activate(&mut game, flipper);
    settle_triggers(&mut game);
    assert_eq!(happened(&mut game).0, flips);
    assert_eq!(hand_size(&game) - hand, 2);
    assert_eq!(life(&game), before);
}

/// "If you won five flips this way, you may cast spells from your hand this turn without paying
/// their mana costs": all five flips won let a spell be cast with no mana, and four of five don't.
#[test]
fn winning_every_flip_lets_spells_be_cast_free() {
    for (last, free) in [(true, true), (false, false)] {
        let (mut game, flipper) = game(FLIPPER.name, &[true, true, true, true, last]);
        let costly = game.give(game.me, COSTLY.name, Zone::Hand);
        assert!(!game.offers_cast(costly), "it can't be paid for");
        activate(&mut game, flipper);
        choose_coins(&mut game, 5);
        assert_eq!(game.offers_cast(costly), free, "the fifth flip won: {last}");
    }
}

/// The coin is flipped once as the creature enters, and decides its power, toughness and keyword.
/// Nobody wins a flip of which only the face matters (see CR 705.2), so a trigger on a flip won
/// doesn't see it.
#[test]
fn a_coin_decides_the_form_a_creature_enters_as() {
    for (heads, power, toughness, keyword) in [
        (true, 5, 2, Keywords::HASTE),
        (false, 2, 5, Keywords::DEFENDER),
    ] {
        let (mut g, _) = game(WATCHER.name, &[heads]);
        let slot = g.give(g.me, TWO_FORMS.name, Zone::Hand);
        happened(&mut g);
        g.pick(super::cast::cast(slot));
        g.pass_both();
        assert_eq!(happened(&mut g).0, [heads]);
        assert!(g.s.stack().is_empty(), "the flip is won by nobody");
        let now = *g.s.derived(slot);
        assert_eq!((now.power, now.toughness), (power, toughness));
        let both = Keywords::HASTE.union(Keywords::DEFENDER);
        assert_eq!(now.keywords.intersection(both), keyword);
    }
}

/// Which of two flips the player keeps, and whether the question was about coin faces alone.
fn keep_flip(game: &mut Game, won: bool, faces_only: bool) {
    let d = game.current();
    assert!(d.prompt.purpose == Purpose::KeepFlip, "{d:?}");
    assert_eq!(d.prompt.most, u16::from(faces_only));
    game.pick(if won { Opt::Yes } else { Opt::No });
}

/// Two coins that agree leave nothing to choose. Two that differ let their player keep either, and
/// the flip they keep is the only one that is won or lost.
#[test]
fn one_of_two_coins_is_ignored() {
    for (flips, kept, won) in [
        ([true, true], None, true),
        ([false, false], None, false),
        ([true, false], Some(true), true),
        ([false, true], Some(false), false),
    ] {
        let (mut game, flipper) = game(ONE_COIN.name, &flips);
        game.give(game.me, DOUBLER.name, Zone::Battlefield);
        game.give(game.me, WATCHER.name, Zone::Battlefield);
        let before = life(&game);
        activate(&mut game, flipper);
        if let Some(kept) = kept {
            keep_flip(&mut game, kept, false);
        }
        assert_eq!(happened(&mut game).0, [won], "{flips:?}");
        settle_triggers(&mut game);
        assert_eq!(life(&game) - before, if won { 10 } else { 0 }, "{flips:?}");
    }
}

/// Another player's ability says nothing of a player's coins.
#[test]
fn only_its_controllers_coins_are_doubled() {
    let (mut game, flipper) = game(ONE_COIN.name, &[false, true]);
    game.give(game.them, DOUBLER.name, Zone::Battlefield);
    activate(&mut game, flipper);
    assert_eq!(happened(&mut game).0, [false]);
}

/// Each coin of "flip three coins" has a pair of its own, and every pair lands before the player
/// ignores a coin of the first that differs. The pair that agrees is told first.
#[test]
fn each_of_several_coins_is_replaced_by_itself() {
    let pairs = [true, false, false, false, false, true];
    let (mut game, flipper) = game(COUNT_HEADS.name, &pairs);
    game.give(game.me, DOUBLER.name, Zone::Battlefield);
    let hand = hand_size(&game);
    activate(&mut game, flipper);
    keep_flip(&mut game, true, true);
    keep_flip(&mut game, true, true);
    assert_eq!(happened(&mut game).0, [false, true, true]);
    assert_eq!(hand_size(&game) - hand, 2);
}

/// A second such ability replaces each of the two coins again, so one of four is kept.
#[test]
fn two_of_them_leave_one_coin_of_four() {
    let (mut game, flipper) = game(ONE_COIN.name, &[false, false, false, true]);
    for _ in 0..2 {
        game.give(game.me, DOUBLER.name, Zone::Battlefield);
    }
    activate(&mut game, flipper);
    keep_flip(&mut game, true, false);
    assert_eq!(happened(&mut game).0, [true]);
}

/// "Until you lose a flip" goes on for as long as the player keeps a coin that won.
#[test]
fn a_flip_until_a_loss_goes_on_with_the_coin_kept() {
    let (mut game, flipper) = game(UNTIL_LOSS.name, &[true, false, true, true, false, true]);
    game.give(game.me, DOUBLER.name, Zone::Battlefield);
    let hand = hand_size(&game);
    activate(&mut game, flipper);
    keep_flip(&mut game, true, false);
    keep_flip(&mut game, false, false);
    assert_eq!(hand_size(&game) - hand, 2);
}

/// Forty coins flipped with a doubler take forty random entries and one answer per differing pair,
/// past the 32 entries of a `Small` record, so a `Large` game resolves them and goes on.
#[test]
fn forty_coins_with_a_doubler_go_on_in_large() {
    const COINS: usize = 40;
    const DIFFERING: usize = COINS / 2;
    const KEPT_WINS: usize = 15;
    let (mut game, flipper) = game(FORTY_COINS.name, &[]);
    game.give(game.me, DOUBLER.name, Zone::Battlefield);
    let before = life(&game);
    game.pick(Opt::Activate {
        slot: flipper,
        ability: ObjectAbility::own(0),
    });
    let mut large = game.s.widen();
    let mut x = Scratch::<Large>::recording();
    let mut chance = Chance::default();
    let pairs = (0..COINS).flat_map(|i| match i % 4 {
        0 | 2 => [true, false],
        1 => [true, true],
        _ => [false, false],
    });
    let me = game.me;
    chance.replay(pairs.map(|won| Random::Flip { player: me, won }));
    x.events.set_chance(Some(chance));
    // The opponent has no plays, so passing once lets the ability resolve to its first choice.
    let Step::Decide(d) = next(&mut large, &game.t, &mut x, &mut Replay) else {
        panic!("the game ended before the ability resolved");
    };
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    apply(&mut large, &game.t, &mut x, &mut Replay, Choice(0));
    for kept in 0..DIFFERING {
        let Step::Decide(d) = next(&mut large, &game.t, &mut x, &mut Replay) else {
            panic!("the game ended after {kept} kept flips");
        };
        assert_eq!(d.prompt.purpose, Purpose::KeepFlip, "{d:?}");
        let wanted = if kept < KEPT_WINS { Opt::Yes } else { Opt::No };
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(wanted))
            .expect("the player may keep either flip");
        apply(&mut large, &game.t, &mut x, &mut Replay, choice);
    }
    assert_eq!(large.outcome(), None);
    assert_eq!(*large.pending(), Pending::None);
    let Step::Decide(d) = next(&mut large, &game.t, &mut x, &mut Replay) else {
        panic!("the game did not go on after the flips resolved");
    };
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    let after = vellum_kernel::Number::to_i64(large.player(me).life());
    assert_eq!(after - before, i64::try_from(10 + KEPT_WINS).unwrap());
    let flips = (x.events.drain()).filter(|e| matches!(e, Event::CoinFlip { .. }));
    assert_eq!(flips.count(), COINS);
}
