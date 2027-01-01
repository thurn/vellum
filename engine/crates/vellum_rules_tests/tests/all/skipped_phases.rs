//! "At the beginning of each opponent's upkeep, that player chooses draw step, main phase, or
//! combat phase. The player skips each instance of the chosen step or phase this turn."
//! ([`ChoiceEffect::OneOfBy`], [`Governed::TakePhase`], see CR 614.10).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Profile};

const fn skips(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::ThatPlayer,
        what,
        when: When::Never,
    }
}
static NO_DRAW: RuleChange = skips(Governed::TakeStep(TurnStep::Draw));
static NO_MAIN: RuleChange = skips(Governed::TakePhase(TurnPhase::Main));
static NO_COMBAT: RuleChange = skips(Governed::TakePhase(TurnPhase::Combat));

static SPINNER: CardDef = card(
    "Test Spinner",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
                &one_of_by(
                    that_player(),
                    &[
                        change_rule(&NO_DRAW, Duration::EndOfTurn),
                        change_rule(&NO_MAIN, Duration::EndOfTurn),
                        change_rule(&NO_COMBAT, Duration::EndOfTurn),
                    ],
                ),
            ),
        ])],
);
const fn adds(after: TurnPhase, phases: &'static [TurnPhase]) -> Effect {
    Effect::Turn(TurnEffect::AdditionalPhases {
        after,
        phases,
        only: None,
    })
}
/// "At the beginning of your first combat each turn, there's an additional main phase after this
/// phase." and "At the beginning of your first postcombat main phase each turn, there's an
/// additional combat phase after this phase.": both added after the choice was made.
static MORE: CardDef = card(
    "Test More",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::first_step(
                TurnStep::BeginningOfCombat,
                Players::You,
            ))
            .effect(&adds(TurnPhase::Combat, &[TurnPhase::Main])),
            Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
                .effect(&adds(TurnPhase::Main, &[TurnPhase::Combat])),
        ])],
);

/// Counts what is played of its controller's turn: 1 life for each draw step, 10 for each main phase
/// and 100 for each combat.
static WITNESS: CardDef = card(
    "Test Witness",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You))
                .effect(&gain_life(you(), 1)),
            Ability::triggered(&Trigger::main_phase(Players::You)).effect(&gain_life(you(), 10)),
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .effect(&gain_life(you(), 100)),
        ])],
);

/// "That player skips their next combat phase this turn", of the player whose upkeep it is.
static SKIP_THEIRS: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipPhaseThisTurn(
    Players::ThatPlayer,
    TurnPhase::Combat,
));
/// "Each opponent skips their next combat phase this turn."
static SKIP_OPPONENTS: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipPhaseThisTurn(
    Players::EachOpponent,
    TurnPhase::Combat,
));
/// Silences the player whose turn it is, from the other side of the table.
static SILENCE: CardDef = card(
    "Test Silence",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
                .effect(&Effect::Keyword(&SKIP_THEIRS)),
        ])],
);
/// Silences a player in its controller's turn, so never that player's own turn.
static EARLY: CardDef = card(
    "Test Early Silence",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&Effect::Keyword(&SKIP_OPPONENTS)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SPINNER, &MORE, &WITNESS, &SILENCE, &EARLY]);
const DECK: &[(u8, &str)] = &[
    (20, LAND.name),
    (3, SPINNER.name),
    (2, MORE.name),
    (2, WITNESS.name),
    (2, SILENCE.name),
    (1, EARLY.name),
];

/// Plays the turn of the opponent of so many Spinners, who makes `choice` for each of them. The
/// life that player's Witness gained them.
fn play(choice: u16, spinners: usize) -> i64 {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..spinners {
        g.give(g.them, SPINNER.name, Zone::Battlefield);
    }
    g.give(g.me, MORE.name, Zone::Battlefield);
    g.give(g.me, WITNESS.name, Zone::Battlefield);
    let life = |g: &Game| i64::from(g.s.player(g.me).life());
    let before = life(&g);
    // The turn before ends first, so that the upkeep begins and the ability triggers.
    g.at(g.them, TurnStep::End);
    let turn = g.s.turn().number() + 1;
    let mut asked = 0;
    loop {
        let d = g.decide();
        if g.s.turn().number() > turn {
            assert_eq!(asked, spinners);
            return life(&g) - before;
        }
        let answer = if d.prompt.purpose == Purpose::OneOf {
            assert_eq!(d.player, g.me, "the player whose upkeep it is chooses");
            asked += 1;
            choice
        } else {
            0
        };
        g.choose(Choice(answer));
    }
}

#[test]
fn the_chosen_step_or_every_phase_of_the_chosen_kind_is_skipped() {
    // A main phase comes after the first combat, and a combat after the first main phase that
    // follows one.
    assert_eq!(play(0, 0), 2 * 100 + 3 * 10 + 1);
    // Of two Spinners the player may choose the same for each, as Fatespinner's ruling says.
    for spinners in [1, 2] {
        assert_eq!(play(0, spinners), 2 * 100 + 3 * 10, "no draw step");
        assert_eq!(
            play(1, spinners),
            100 + 1,
            "no main phase, so none adds a combat"
        );
        assert_eq!(
            play(2, spinners),
            2 * 10 + 1,
            "no combat, the added one neither"
        );
    }
}

/// Plays the turn that follows the end step of the opponent of `silences`, and returns the life
/// that player's Witness gained them.
fn silenced_turn(silences: &[&str]) -> i64 {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, MORE.name, Zone::Battlefield);
    g.give(g.me, WITNESS.name, Zone::Battlefield);
    for name in silences {
        g.give(g.them, name, Zone::Battlefield);
    }
    // Their turn, so that an upkeep of theirs comes before the turn counted.
    g.at(g.them, TurnStep::End);
    let before = i64::from(g.s.player(g.me).life());
    let turn = g.s.turn().number() + 1;
    loop {
        g.decide();
        if g.s.turn().number() > turn {
            return i64::from(g.s.player(g.me).life()) - before;
        }
        g.choose(Choice(0));
    }
}

#[test]
fn a_skip_of_this_turn_takes_only_the_next_phase_of_its_kind() {
    // The first combat is skipped. The main phase that follows it adds a combat, which is played
    // and adds a main phase.
    assert_eq!(silenced_turn(&[SILENCE.name]), 100 + 3 * 10 + 1);
    // Two of them skip two combats, the added one too.
    assert_eq!(silenced_turn(&[SILENCE.name, SILENCE.name]), 2 * 10 + 1);
}

#[test]
fn a_skip_of_this_turn_ends_with_the_turn_it_began_in() {
    assert_eq!(silenced_turn(&[EARLY.name]), 2 * 100 + 3 * 10 + 1);
}
