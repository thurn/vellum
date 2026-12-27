//! "Whenever you or another permanent you control becomes the target of a spell or ability an
//! opponent controls": a player who becomes a target (CR 115.1, CR 603.2e) triggers it as a
//! permanent does, once for each spell or ability, however it came to target them.
//!
//! A sentinel gains its controller 10 life for each trigger, so a life total counts them.

use vellum_card::effect::build::{
    controller_of, counter, gain_life, lose_life, sequence, target, target_player, unless, you,
};
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, Cost, Effect, Face, Filter, ObjectAbility, Objects,
    Players, Recipients, SpecIx, StackEffect, Subject, TargetChange, TargetKind, TargetSpec,
    Trigger, TriggerEvent, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// "Whenever you or another permanent you control becomes the target of a spell or ability an
/// opponent controls".
static YOU_OR_YOURS: Trigger = Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY
    .whose(Players::EachOpponent)
    .also(
        &const {
            Trigger::of(
                TriggerEvent::BecomesTargetOfSpellOrAbility,
                Subject::Another(Filter::Whose(&Players::You)),
            )
            .whose(Players::EachOpponent)
        },
    );

/// "This deals 1 damage to any target."
const PING_EFFECT: Effect = Effect::DealDamage {
    to: Recipients::Both(target_player(), target()),
    amount: Amount::Fixed(1),
};

static SENTINEL: CardDef = card(
    "Test Sentinel",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&YOU_OR_YOURS).effect(&gain_life(you(), 10))]),
);

/// "Whenever you become the target of a spell, you gain 10 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(5, 5)
        .abilities(&[
            Ability::triggered(&Trigger::YOU_BECOME_TARGET_OF_SPELL).effect(&gain_life(you(), 10))
        ]),
);

/// "..., counter that spell or ability unless its controller pays {1}."
static TOLL: CardDef = card(
    "Test Toll",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&YOU_OR_YOURS).effect(&unless(
            &counter(Objects::TriggeredOn),
            controller_of(Objects::TriggeredOn),
            Cost::mana(vellum_card::ManaCost::generic(1)),
        ))]),
);

static PING: CardDef = card(
    "Test Ping",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&PING_EFFECT)]),
);

/// "Target player loses 1 life and target permanent's controller loses 1 life."
static PAIR: CardDef = card(
    "Test Pair",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::player(), TargetSpec::permanent(Filter::Any)])
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                lose_life(controller_of(Objects::Target(SpecIx::new(1))), 1),
            ]))]),
);

/// "Target player loses 1 life. Target player loses 1 life." The two may be one player.
static TWICE: CardDef = card(
    "Test Twice",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::player(), TargetSpec::player()])
            .effect(&lose_life(target_player(), 1))]),
);

/// "Copy target spell."
static COPY: CardDef = card(
    "Test Copy",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::CopySpell {
                spells: Objects::Target(SpecIx::new(0)),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            })]),
);

/// "Change the target of target spell with a single target."
static SWERVE: CardDef = card(
    "Test Swerve",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell().with_a_single_target())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: Objects::Target(SpecIx::new(0)),
                how: TargetChange::ChangeTheTarget,
            }))]),
);

/// "You may choose new targets for target spell."
static SHIFT: CardDef = card(
    "Test Shift",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: Objects::Target(SpecIx::new(0)),
                how: TargetChange::ChooseNew,
            }))]),
);

static SNIPER: CardDef = card(
    "Test Sniper",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&PING_EFFECT)]),
);

static HERALD: CardDef = card(
    "Test Herald",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&PING_EFFECT)]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SENTINEL, &TOLL, &PING, &PAIR, &TWICE, &COPY, &SWERVE, &SHIFT, &SNIPER, &HERALD,
    &WATCHER,
]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Sentinel"),
    (1, "Test Toll"),
    (2, "Test Ping"),
    (1, "Test Pair"),
    (1, "Test Twice"),
    (1, "Test Copy"),
    (1, "Test Swerve"),
    (1, "Test Shift"),
    (2, "Test Sniper"),
    (1, "Test Herald"),
    (1, "Test Watcher"),
];

/// The main phase of `active`, with `guard` on my battlefield.
fn guarded(guard: &str, active: fn(&Game) -> Seat) -> (Game, Seat, Seat) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, guard, Zone::Battlefield);
    let active = active(&g);
    g.main(active);
    (g, me, them)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// Both players pass until the stack is empty.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

/// Chooses each of `targets` in turn. A choice among objects alone is answered with the object,
/// and the game takes a sole legal target itself.
fn aim(g: &mut Game, targets: &[Opt]) {
    for &target in targets {
        if g.current().kind != DecisionKind::Target {
            return;
        }
        match target {
            Opt::Object(slot) if g.decide().candidates.option(Choice(0)).is_none() => {
                g.pick_object(slot);
            }
            target => g.pick(target),
        }
    }
}

/// The player with priority casts `name` at `targets`.
fn casts(g: &mut Game, player: Seat, name: &str, targets: &[Opt]) {
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
    aim(g, targets);
}

#[test]
fn an_opponents_spell_that_targets_you_triggers_it() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    casts(&mut g, them, PING.name, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 29);
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
}

#[test]
fn an_opponents_spell_that_targets_another_permanent_of_yours_triggers_it() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    let sniper = g.give(me, SNIPER.name, Zone::Battlefield);
    casts(&mut g, them, PING.name, &[Opt::Object(sniper)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 30);
}

#[test]
fn a_spell_that_targets_you_and_a_permanent_of_yours_triggers_it_for_each() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    let sniper = g.give(me, SNIPER.name, Zone::Battlefield);
    casts(
        &mut g,
        them,
        PAIR.name,
        &[Opt::Player(me), Opt::Object(sniper)],
    );
    settle(&mut g);
    assert_eq!(life(&g, me), 38);
}

#[test]
fn a_spell_that_targets_you_and_the_source_triggers_it_once() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    // It is the only permanent so far.
    let source = g.s.battlefield().iter().copied().next();
    let source = source.expect("the sentinel");
    g.give(them, SNIPER.name, Zone::Battlefield);
    casts(
        &mut g,
        them,
        PAIR.name,
        &[Opt::Player(me), Opt::Object(source)],
    );
    settle(&mut g);
    assert_eq!(life(&g, me), 28);
}

#[test]
fn a_spell_that_targets_you_twice_triggers_it_once() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    casts(
        &mut g,
        them,
        TWICE.name,
        &[Opt::Player(me), Opt::Player(me)],
    );
    settle(&mut g);
    assert_eq!(life(&g, me), 29);
}

#[test]
fn a_spell_that_targets_an_opponent_or_that_you_control_does_not_trigger_it() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    casts(&mut g, them, PING.name, &[Opt::Player(them)]);
    settle(&mut g);
    assert_eq!((life(&g, me), life(&g, them)), (20, 19));

    let (mut g, me, _) = guarded(SENTINEL.name, |g| g.me);
    casts(&mut g, me, PING.name, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 19);
}

#[test]
fn activated_and_triggered_abilities_that_target_you_trigger_it() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    let sniper = g.give(them, SNIPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: sniper,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    aim(&mut g, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 29);

    casts(&mut g, them, HERALD.name, &[]);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Target);
    aim(&mut g, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 38);
}

#[test]
fn a_copy_that_targets_you_triggers_it_again() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    casts(&mut g, them, PING.name, &[Opt::Player(me)]);
    casts(&mut g, them, COPY.name, &[]);
    settle(&mut g);
    assert_eq!(life(&g, me), 38, "two triggers and 2 damage");
}

#[test]
fn a_spell_whose_target_is_changed_to_you_triggers_it() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    casts(&mut g, them, PING.name, &[Opt::Player(them)]);
    casts(&mut g, them, SWERVE.name, &[]);
    // The new target is the one other player, which the game takes.
    settle(&mut g);
    assert_eq!((life(&g, me), life(&g, them)), (29, 20));
}

#[test]
fn a_change_of_targets_does_not_trigger_it_for_a_player_who_was_a_target_already() {
    let (mut g, me, them) = guarded(SENTINEL.name, |g| g.them);
    casts(
        &mut g,
        them,
        TWICE.name,
        &[Opt::Player(them), Opt::Player(me)],
    );
    casts(&mut g, them, SHIFT.name, &[]);
    g.pass_both();
    // The first target changes to me, and the second, which is me already, is kept.
    g.pick(Opt::Player(me));
    g.pick(Opt::Player(me));
    settle(&mut g);
    assert_eq!((life(&g, me), life(&g, them)), (29, 20), "one trigger");
}

#[test]
fn a_spell_or_ability_whose_controller_cannot_pay_is_countered() {
    let (mut g, me, them) = guarded(TOLL.name, |g| g.them);
    casts(&mut g, them, PING.name, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 20);

    let sniper = g.give(them, SNIPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: sniper,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    aim(&mut g, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 20);
}

/// "Whenever you become the target of a spell": a spell of any player, and no ability.
#[test]
fn a_trigger_on_spells_alone_ignores_abilities() {
    let (mut g, me, them) = guarded(WATCHER.name, |g| g.them);
    let sniper = g.give(them, SNIPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: sniper,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    aim(&mut g, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 19, "an ability");

    casts(&mut g, them, PING.name, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 28, "an opponent's spell");

    casts(&mut g, them, PING.name, &[Opt::Object(sniper)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 28, "a spell at a permanent");

    let (mut g, me, _) = guarded(WATCHER.name, |g| g.me);
    casts(&mut g, me, PING.name, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 29, "your own spell");
}

#[test]
fn a_trigger_on_spells_alone_counts_each_spell_once_however_it_came_to_target_you() {
    let (mut g, me, them) = guarded(WATCHER.name, |g| g.them);
    let twice = [Opt::Player(me), Opt::Player(me)];
    casts(&mut g, them, TWICE.name, &twice);
    settle(&mut g);
    assert_eq!(life(&g, me), 29, "one spell with two targets");

    casts(&mut g, them, PING.name, &[Opt::Player(me)]);
    casts(&mut g, them, COPY.name, &[]);
    settle(&mut g);
    assert_eq!(life(&g, me), 47, "a spell and its copy");

    casts(&mut g, them, PING.name, &[Opt::Player(them)]);
    casts(&mut g, them, SWERVE.name, &[]);
    g.pass_both();
    aim(&mut g, &[Opt::Player(me)]);
    settle(&mut g);
    assert_eq!(life(&g, me), 56, "a spell whose target changed");
}
