//! Effects that wait for the next time something happens, and what a permanent remembers of how
//! its spell was cast, with test-only cards: "skips their next untap step", "the next time it
//! adapts this turn, it adapts as though it had no +1/+1 counters on it", and "when this enters,
//! if you cast it during your main phase".
//!
//! Implements: none. Exercises CR 614.10a, CR 701.46a and CR 603.4.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, object_index};
use super::countdowns::settle;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Seat, Slot};

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "{0}: Adapt 2."
static ADAPTER: CardDef = card(
    "Test Adapter",
    &[Face {
        abilities: &[Ability::activated(Cost::mana(mana("{0}"))).effect(&Effect::Adapt(2))],
        ..CREATURE
    }],
);

/// "The next time target creature adapts this turn, it adapts as though it had no +1/+1 counters
/// on it."
static BARE: CardDef =
    card(
        "Test Bare",
        &[Face {
            types: Types::INSTANT,
            abilities: &[Ability::spell().target(&TargetSpec::creature()).effect(
                &Effect::Keyword(&KeywordEffect::NextTime(NextTime::AdaptAsBare(target()))),
            )],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    );

/// "Each opponent skips their next untap step."
static SKIP: CardDef = card(
    "Test Skip",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextTime(
                NextTime::SkipUntapStep(each_opponent()),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Creatures each opponent controls don't untap during that player's next untap step."
static KEEP: CardDef = card(
    "Test Keep",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextTime(
                NextTime::KeepTapped(each_opponent(), Types::CREATURE),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Creatures don't untap during each opponent's next untap step."
static KEEP_ALL: CardDef = card(
    "Test Keep All",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextTime(
                NextTime::KeepAllTapped(each_opponent(), Types::CREATURE),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Untap all permanents you control during each other player's untap step."
static MUSE: CardDef = card(
    "Test Muse",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&MUSE_UNTAPS)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static MUSE_UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(Filter::Whose(&Players::You)),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

/// "Flash. When this creature enters, if you cast it during your main phase, you gain 3 life."
static MARK: CardDef = card(
    "Test Mark",
    &[Face {
        keywords: Keywords::FLASH,
        abilities: &[
            when_enters(&gain_life(you(), 3)).only_if(&Condition::AsCast(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Phase(TurnPhase::Main),
            })),
        ],
        ..CREATURE
    }],
);

/// "Flash. You may have this creature enter as a copy of any creature on the battlefield."
static CLONE: CardDef = card(
    "Test Clone",
    &[Face {
        keywords: Keywords::FLASH,
        abilities: &[Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::CREATURE),
            None,
        ))],
        ..CREATURE
    }],
);

/// "Each opponent skips their next combat phase."
static SKIP_COMBAT: CardDef = card(
    "Test Skip Combat",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextTime(
                NextTime::SkipPhase(each_opponent(), TurnPhase::Combat),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "After this phase, there is an additional combat phase."
static EXTRA_COMBAT: CardDef = card(
    "Test Extra Combat",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat],
                only: None,
            })),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "After this phase, there is an additional combat phase. Creatures can't attack during that
/// combat phase."
static PEACEFUL_COMBAT: CardDef = card(
    "Test Peaceful Combat",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat],
                only: Some(&RuleChange {
                    players: Players::You,
                    what: Governed::Attack(permanents(creature())),
                    when: When::Never,
                }),
            })),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You skip your next turn."
static SKIP_TURN: CardDef = card(
    "Test Skip Turn",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextTime(
                NextTime::SkipTurn(Players::You),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Take an extra turn after this one."
static EXTRA_TURN: CardDef = card(
    "Test Extra Turn",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&vellum_card::effect::build::extra_turn(Players::You))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ADAPTER,
    &BARE,
    &SKIP,
    &KEEP,
    &KEEP_ALL,
    &MUSE,
    &MARK,
    &CLONE,
    &SKIP_COMBAT,
    &EXTRA_COMBAT,
    &PEACEFUL_COMBAT,
    &SKIP_TURN,
    &EXTRA_TURN,
]);
const DECK: &Decklist = &[
    (12, "Test Land"),
    (1, "Test Adapter"),
    (2, "Test Bare"),
    (2, "Test Skip"),
    (1, "Test Keep"),
    (1, "Test Keep All"),
    (1, "Test Muse"),
    (2, "Test Mark"),
    (1, "Test Clone"),
    (4, "Test Skip Combat"),
    (2, "Test Extra Combat"),
    (1, "Test Peaceful Combat"),
    (4, "Test Skip Turn"),
    (2, "Test Extra Turn"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts `name` from `me`'s hand at `at`, if it has a target, and resolves the spell alone.
fn cast_named(g: &mut Game, name: &str, at: Option<Slot>) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    while let d = g.current()
        && d.kind != DecisionKind::Priority
    {
        g.choose(at.and_then(|at| object_index(&d, at)).unwrap_or(Choice(0)));
    }
    g.pass_both();
    slot
}

/// Activates the adapt ability of `slot`, resolves it, and says how many +1/+1 counters it has.
fn adapt(g: &mut Game, slot: Slot) -> u32 {
    let d = g.current();
    let activates = (0..d.len())
        .map(|i| Choice(u16::try_from(i).unwrap()))
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot: source, .. }) if source == slot)
        })
        .expect("adapt can be activated whatever counters there are");
    g.choose(activates);
    g.pass_both();
    g.s.counters_of(slot, CounterKind::PlusOne).into()
}

#[test]
fn the_next_adapting_alone_ignores_counters() {
    let mut g = game();
    let adapter = g.give(g.me, ADAPTER.name, Zone::Battlefield);
    assert_eq!(adapt(&mut g, adapter), 2);
    assert_eq!(adapt(&mut g, adapter), 2, "it has counters");
    cast_named(&mut g, BARE.name, Some(adapter));
    assert_eq!(adapt(&mut g, adapter), 4, "as though it had none");
    assert_eq!(adapt(&mut g, adapter), 4, "the effect was used up");
}

#[test]
fn adapting_with_no_counters_uses_up_every_such_effect() {
    let mut g = game();
    let adapter = g.give(g.me, ADAPTER.name, Zone::Battlefield);
    cast_named(&mut g, BARE.name, Some(adapter));
    cast_named(&mut g, BARE.name, Some(adapter));
    assert_eq!(adapt(&mut g, adapter), 2);
    assert_eq!(adapt(&mut g, adapter), 2, "both were about the first time");
    assert!(g.s.effects().is_empty());
}

#[test]
fn an_unused_adapt_effect_ends_with_the_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let adapter = g.give(me, ADAPTER.name, Zone::Battlefield);
    cast_named(&mut g, BARE.name, Some(adapter));
    advance(&mut g, them);
    assert!(g.s.effects().is_empty());
}

/// Passes until it is `active`'s turn, in their precombat main phase, with an empty stack.
fn advance(g: &mut Game, active: Seat) {
    loop {
        let d = g.decide();
        let priority = d.kind == DecisionKind::Priority;
        if g.s.turn().active() == active
            && g.s.turn().step() == TurnStep::PrecombatMain
            && g.s.stack().is_empty()
            && priority
        {
            return;
        }
        if priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

#[test]
fn two_effects_skip_the_next_two_untap_steps_of_that_player_alone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, ADAPTER.name, Zone::Battlefield);
    let theirs = g.give(them, ADAPTER.name, Zone::Battlefield);
    cast_named(&mut g, SKIP.name, None);
    cast_named(&mut g, SKIP.name, None);
    g.s.board().set_tapped(mine, true);
    g.s.board().set_tapped(theirs, true);
    for left in [1, 0] {
        advance(&mut g, them);
        assert!(g.s.object(theirs).is_tapped());
        assert_eq!(g.s.effects().len(), left, "one is satisfied each time");
        advance(&mut g, me);
        assert!(!g.s.object(mine).is_tapped());
    }
    advance(&mut g, them);
    assert!(!g.s.object(theirs).is_tapped(), "the third is played");
}

/// The permanents are those the player controls as their untap step comes, of the types named,
/// and one step uses the effect up.
#[test]
fn permanents_kept_tapped_include_later_arrivals_for_one_untap_step() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, ADAPTER.name, Zone::Battlefield);
    let theirs = g.give(them, ADAPTER.name, Zone::Battlefield);
    let land = g.give(them, LAND.name, Zone::Battlefield);
    cast_named(&mut g, KEEP.name, None);
    let later = g.give(them, MARK.name, Zone::Battlefield);
    for slot in [mine, theirs, land, later] {
        g.s.board().set_tapped(slot, true);
    }
    advance(&mut g, them);
    assert!(g.s.object(theirs).is_tapped());
    assert!(g.s.object(later).is_tapped(), "it arrived after the effect");
    assert!(!g.s.object(land).is_tapped(), "a land is not named");
    assert!(g.s.effects().is_empty());
    advance(&mut g, me);
    assert!(!g.s.object(mine).is_tapped());
    advance(&mut g, them);
    assert!(!g.s.object(theirs).is_tapped());
    assert!(!g.s.object(later).is_tapped());
}

/// "Creatures don't untap during target player's next untap step" is about every creature, whoever
/// controls it as that step comes.
#[test]
fn creatures_of_every_player_are_kept_tapped_in_that_players_untap_step() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, MUSE.name, Zone::Battlefield);
    let mine = g.give(me, ADAPTER.name, Zone::Battlefield);
    let land = g.give(me, LAND.name, Zone::Battlefield);
    let theirs = g.give(them, ADAPTER.name, Zone::Battlefield);
    cast_named(&mut g, KEEP_ALL.name, None);
    for slot in [mine, theirs, land] {
        g.s.board().set_tapped(slot, true);
    }
    advance(&mut g, them);
    assert!(g.s.object(theirs).is_tapped());
    assert!(g.s.object(mine).is_tapped(), "it untaps in that step too");
    assert!(!g.s.object(land).is_tapped(), "a land is not named");
    assert!(g.s.effects().is_empty(), "one step uses it up");
    advance(&mut g, me);
    assert!(!g.s.object(mine).is_tapped());
}

#[test]
fn permanents_kept_tapped_wait_past_a_skipped_untap_step() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, ADAPTER.name, Zone::Battlefield);
    cast_named(&mut g, KEEP.name, None);
    cast_named(&mut g, SKIP.name, None);
    g.s.board().set_tapped(theirs, true);
    for left in [1, 0] {
        advance(&mut g, them);
        assert!(g.s.object(theirs).is_tapped());
        assert_eq!(g.s.effects().len(), left);
        advance(&mut g, me);
    }
    advance(&mut g, them);
    assert!(!g.s.object(theirs).is_tapped());
}

/// The life `me` gains from casting `name` in their own turn or the other player's, at `step`, with a
/// Mark of the other player's to copy.
fn gained(name: &str, mine: bool, step: TurnStep) -> i32 {
    let mut g = game();
    g.give(g.them, MARK.name, Zone::Battlefield);
    let slot = g.give(g.me, name, Zone::Hand);
    let active = if mine { g.me } else { g.them };
    g.at(active, step);
    // Priority is the caster's, in either player's turn.
    g.s.board().set_priority(g.me);
    let before = i32::from(g.s.player(g.me).life());
    g.pick(cast(slot));
    while g.s.object(slot).zone() != Zone::Battlefield {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            // The open decision, a pass, whether or not the player is asked.
            g.choose(Choice(0));
        } else {
            // Copy the Mark, the only creature.
            let copies = (0..d.len())
                .map(|i| Choice(u16::try_from(i).unwrap()))
                .find(|&c| matches!(d.candidates.option(c), Some(Opt::Object(_) | Opt::Yes)));
            g.choose(copies.unwrap_or(Choice(0)));
        }
    }
    settle(&mut g);
    i32::from(g.s.player(g.me).life()) - before
}

#[test]
fn a_permanent_remembers_whether_it_was_cast_during_its_casters_main_phase() {
    for name in [MARK.name, CLONE.name] {
        assert_eq!(gained(name, true, TurnStep::PrecombatMain), 3, "{name}");
        assert_eq!(gained(name, true, TurnStep::PostcombatMain), 3, "{name}");
        assert_eq!(gained(name, true, TurnStep::Upkeep), 0, "{name}");
        assert_eq!(gained(name, false, TurnStep::PrecombatMain), 0, "{name}");
    }
}

#[test]
fn a_permanent_put_onto_the_battlefield_was_not_cast() {
    let mut g = game();
    let before = g.s.player(g.me).life();
    g.give(g.me, MARK.name, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.s.player(g.me).life(), before);
}

/// CR 603.4: "it checks the stated condition again as it resolves", and how the permanent was
/// cast does not change as it leaves.
#[test]
fn the_ability_still_resolves_once_its_permanent_has_left() {
    let mut g = game();
    let before = i32::from(g.s.player(g.me).life());
    let mark = cast_named(&mut g, MARK.name, None);
    let _ = g.current();
    assert_eq!(g.s.stack().len(), 1, "it triggered");
    g.s.board().place(mark, Zone::Graveyard).unwrap();
    settle(&mut g);
    assert_eq!(i32::from(g.s.player(g.me).life()) - before, 3);
}

/// Passes until it is `next_active`'s precombat main phase (after leaving the current turn),
/// returning how many times `active` was offered `DecisionKind::Attacker` during `active`'s turn.
fn count_combats_until(g: &mut Game, active: Seat, next_active: Seat) -> usize {
    let start_turn = g.s.turn().number();
    let mut combats = 0;
    loop {
        let d = g.decide();
        if g.s.turn().number() > start_turn
            && g.s.turn().active() == next_active
            && g.s.turn().step() == TurnStep::PrecombatMain
            && g.s.stack().is_empty()
            && d.kind == DecisionKind::Priority
        {
            return combats;
        }
        if g.s.turn().active() == active && d.kind == DecisionKind::Attacker {
            combats += 1;
            // Choose Done (no attackers) so creatures stay untapped for subsequent turns.
            g.pick(Opt::Done);
        } else if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

#[test]
fn two_effects_skip_the_next_two_combat_phases_of_that_player_alone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // Give both players a creature on turn 1; after turn 1 both can attack on their turns.
    g.give(me, ADAPTER.name, Zone::Battlefield);
    g.give(them, ADAPTER.name, Zone::Battlefield);
    // Advance to turn 3 (`me`'s second turn) so neither creature has summoning sickness.
    advance(&mut g, them);
    advance(&mut g, me);
    cast_named(&mut g, SKIP_COMBAT.name, None);
    cast_named(&mut g, SKIP_COMBAT.name, None);
    assert_eq!(g.s.effects().len(), 2, "two skip effects active");
    // My own combat phase is not skipped.
    assert_eq!(count_combats_until(&mut g, me, them), 1);
    assert_eq!(g.s.effects().len(), 2, "my combat did not consume skips");
    // Opponent's first two combat phases are skipped, leaving 1 then 0 effects.
    for left in [1, 0] {
        assert_eq!(
            count_combats_until(&mut g, them, me),
            0,
            "opponent's combat phase skipped (left={left})"
        );
        assert_eq!(g.s.effects().len(), left, "one skip effect used per phase");
        assert_eq!(
            count_combats_until(&mut g, me, them),
            1,
            "my combat phase still happens"
        );
    }
    // Opponent's third turn has their normal combat phase.
    assert_eq!(count_combats_until(&mut g, them, me), 1);
}

#[test]
fn skip_next_combat_skips_extra_combat_first_and_not_combat_in_progress() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // Give opponent a creature on turn 1 so it can attack on turn 2.
    g.give(them, ADAPTER.name, Zone::Battlefield);
    advance(&mut g, them);
    // Opponent adds an extra combat phase (so they have 2 combat phases this turn).
    let extra = g.give(them, EXTRA_COMBAT.name, Zone::Hand);
    g.pick(cast(extra));
    g.pass_both();
    // Pass priority to `me` so `me` can cast SKIP_COMBAT once.
    let skip = g.give(me, SKIP_COMBAT.name, Zone::Hand);
    g.pick(Opt::Pass);
    g.pick(cast(skip));
    g.pass_both();
    // Give `me` a second SKIP_COMBAT in hand so `me` gets priority during opponent's combat.
    let late = g.give(me, SKIP_COMBAT.name, Zone::Hand);
    let mut combats = 0;
    let mut cast_during_combat = false;
    let start_turn = g.s.turn().number();
    loop {
        let d = g.decide();
        if g.s.turn().number() > start_turn
            && g.s.turn().active() == me
            && g.s.turn().step() == TurnStep::PrecombatMain
            && g.s.stack().is_empty()
            && d.kind == DecisionKind::Priority
        {
            break;
        }
        if g.s.turn().active() == them
            && g.s.turn().step() == TurnStep::BeginningOfCombat
            && d.kind == DecisionKind::Priority
            && d.player == me
            && !cast_during_combat
        {
            g.pick(cast(late));
            g.pass_both();
            cast_during_combat = true;
            continue;
        }
        if g.s.turn().active() == them && d.kind == DecisionKind::Attacker {
            combats += 1;
            g.pick(Opt::Done);
        } else if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
    assert!(cast_during_combat, "cast second skip during combat");
    assert_eq!(
        combats, 1,
        "first combat skipped, extra combat played despite skip cast during BeginningOfCombat"
    );
    assert_eq!(
        g.s.effects().len(),
        1,
        "combat-in-progress skip waits for next combat"
    );
    // Opponent's next turn's combat phase is skipped by the effect cast during combat.
    advance(&mut g, them);
    assert_eq!(count_combats_until(&mut g, them, me), 0);
    assert!(g.s.effects().is_empty());
}

#[test]
fn a_rule_for_a_skipped_added_combat_never_applies_to_a_later_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(them, ADAPTER.name, Zone::Battlefield);
    advance(&mut g, them);
    let peaceful = g.give(them, PEACEFUL_COMBAT.name, Zone::Hand);
    g.pick(cast(peaceful));
    g.pass_both();
    let skip = g.give(me, SKIP_COMBAT.name, Zone::Hand);
    g.pick(Opt::Pass);
    g.pick(cast(skip));
    g.pass_both();
    // The added combat is skipped, and the creature can attack in the turn's own combat.
    assert_eq!(count_combats_until(&mut g, them, me), 1);
}

/// Advances to the next turn's precombat main phase and returns its active player.
fn next_turn_active(g: &mut Game) -> Seat {
    let start_turn = g.s.turn().number();
    loop {
        let d = g.current();
        if g.s.turn().number() > start_turn
            && g.s.turn().step() == TurnStep::PrecombatMain
            && d.kind == DecisionKind::Priority
        {
            return g.s.turn().active();
        }
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

#[test]
fn skip_next_turn_twice_skips_next_two_turns_not_current() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // Activating twice on your own turn does not end the current turn; it skips your next two.
    let first = g.give(me, SKIP_TURN.name, Zone::Hand);
    g.pick(cast(first));
    g.pass_both();
    let second = g.give(me, SKIP_TURN.name, Zone::Hand);
    g.pick(cast(second));
    g.pass_both();
    assert_eq!(g.s.turn().active(), me, "current turn is not skipped");
    assert_eq!(next_turn_active(&mut g), them, "opponent takes turn 1");
    assert_eq!(next_turn_active(&mut g), them, "my first turn is skipped");
    assert_eq!(next_turn_active(&mut g), them, "my second turn is skipped");
    assert_eq!(next_turn_active(&mut g), me, "I take my third turn");
    assert!(g.s.effects().is_empty());
}

#[test]
fn skip_next_turn_cancels_extra_turn_in_either_order() {
    for skip_first in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let skip = g.give(me, SKIP_TURN.name, Zone::Hand);
        let extra = g.give(me, EXTRA_TURN.name, Zone::Hand);
        if skip_first {
            g.pick(cast(skip));
            g.pass_both();
            g.pick(cast(extra));
            g.pass_both();
        } else {
            g.pick(cast(extra));
            g.pass_both();
            g.pick(cast(skip));
            g.pass_both();
        }
        // The extra turn is the next turn I would take, so it is skipped and opponent goes next.
        assert_eq!(next_turn_active(&mut g), them);
        assert_eq!(next_turn_active(&mut g), me);
        assert!(g.s.effects().is_empty());
    }
}
