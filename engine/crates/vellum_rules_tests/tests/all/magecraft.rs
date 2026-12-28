//! "Whenever you cast or copy an instant or sorcery spell" (magecraft): it triggers on each
//! spell its controller casts and on each copy of a spell put on the stack under their control
//! (CR 707.10), and on nothing the opponent casts or copies.
//!
//! `TriggerCause::CastOrCopySpell` has an ability that such a cast or copy caused trigger an
//! additional time (CR 603.2d).
//!
//! The apprentice gains its controller 10 life each time it triggers, so a life total counts
//! the triggers.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::phrases::instant_or_sorcery;
use vellum_card::{
    Ability, Amount, CardDef, Effect, Face, Filter, Objects, Players, SpecIx, TargetKind,
    TargetSpec, Trigger, Types,
};
use vellum_card::{
    Condition, Cost, Governed, RuleChange, TriggerCause, TriggerSources, When, ZoneSet,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Step, apply,
    next,
};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// Witherbloom Apprentice's shape: "Magecraft — Whenever you cast or copy an instant or
/// sorcery spell, you gain 10 life."
static APPRENTICE: CardDef = card(
    "Test Apprentice",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::triggered(
            &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
        )
        .effect(&gain_life(you(), 10))
        .magecraft()]),
);

/// "You gain 1 life."
static SOOTHE: CardDef = card(
    "Test Magecraft Soothe",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))]),
);

/// "Copy target spell."
static COPY: CardDef = card(
    "Test Magecraft Copy",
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

/// "Tap target creature."
static TAP: CardDef = card(
    "Test Magecraft Tap",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(Objects::Target(SpecIx::new(0))))]),
);

/// "Copy target spell three times. You may choose new targets for the copies."
static TRIPLE: CardDef = card(
    "Test Magecraft Triple",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::CopySpell {
                spells: Objects::Target(SpecIx::new(0)),
                count: Amount::Fixed(3),
                except: None,
                new_targets: true,
                controller: Players::You,
            })]),
);

/// "Copy target spell 1,000,000,000 times."
static BILLION: CardDef = card(
    "Test Magecraft Billion",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::CopySpell {
                spells: Objects::Target(SpecIx::new(0)),
                count: Amount::Times(
                    250,
                    &Amount::Times(250, &Amount::Times(250, &Amount::Fixed(64))),
                ),
                except: None,
                new_targets: false,
                controller: Players::You,
            })]),
);

/// A 2/2 creature with nothing else.
static BEAR: CardDef = card(
    "Test Magecraft Bear",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2),
);

/// "If you casting or copying an instant or sorcery spell causes a triggered ability of a
/// permanent you control to trigger, that ability triggers an additional time."
static VOICE: CardDef = card(
    "Test Voice",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Any),
                cause: TriggerCause::CastOrCopySpell(&const { instant_or_sorcery() }),
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        })]),
);

/// "Whenever a player casts a spell, you gain 10 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::casts(Players::EachPlayer, Filter::Any) },
        )
        .effect(&gain_life(you(), 10))]),
);

/// "Whenever you play a card, you gain 10 life."
static ACTOR: CardDef = card(
    "Test Actor",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::plays_from(Players::You, ZoneSet::ALL) },
        )
        .effect(&gain_life(you(), 10))]),
);

/// "Whenever a spell or ability is put onto the stack, if it has a single target, you gain 10
/// life."
static LISTENER: CardDef = card(
    "Test Listener",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::PUT_ONTO_STACK)
            .only_if(&Condition::HasSingleTarget(Objects::TriggeredOn))
            .effect(&gain_life(you(), 10))]),
);

/// "{T}: Tap target creature."
static TAPPER: CardDef = card(
    "Test Tapper",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::Tap(Objects::Target(SpecIx::new(0))))]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &APPRENTICE,
    &SOOTHE,
    &COPY,
    &TAP,
    &TRIPLE,
    &BILLION,
    &BEAR,
    &VOICE,
    &WATCHER,
    &ACTOR,
    &LISTENER,
    &TAPPER,
]);

const DECK: &Decklist = &[
    (24, "Test Land"),
    (2, "Test Apprentice"),
    (4, "Test Magecraft Soothe"),
    (2, "Test Magecraft Copy"),
    (1, "Test Magecraft Tap"),
    (1, "Test Magecraft Triple"),
    (1, "Test Magecraft Billion"),
    (2, "Test Magecraft Bear"),
    (2, "Test Voice"),
    (1, "Test Watcher"),
    (1, "Test Actor"),
    (1, "Test Listener"),
    (1, "Test Tapper"),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, APPRENTICE.name, Zone::Battlefield);
    g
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

/// `player` casts `name` from their library onto the stack, leaving priority with them.
fn cast_one(g: &mut Game, player: Seat, name: &str) {
    let spell = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
}

#[test]
fn casting_an_instant_or_sorcery_triggers_it() {
    let mut g = game();
    let me = g.me;
    cast_one(&mut g, me, SOOTHE.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 31);
}

#[test]
fn copying_a_spell_triggers_it_for_the_cast_and_for_the_copy() {
    let mut g = game();
    let me = g.me;
    cast_one(&mut g, me, SOOTHE.name);
    // The trigger of the first cast resolves, with the spell still on the stack.
    g.pass_both();
    assert_eq!(life(&g, me), 30);
    // The spell is the copy spell's one legal target, which the game takes.
    cast_one(&mut g, me, COPY.name);
    settle(&mut g);
    assert_eq!(
        life(&g, me),
        20 + 10 + 10 + 10 + 1 + 1,
        "three triggers: the spell, the copy spell, the copy; the spell and its copy gain 1 each"
    );
}

#[test]
fn a_creature_spell_does_not_trigger_it() {
    let mut g = game();
    let me = g.me;
    cast_one(&mut g, me, BEAR.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 20);
}

#[test]
fn a_copy_the_opponent_makes_of_my_spell_does_not_trigger_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    cast_one(&mut g, me, SOOTHE.name);
    g.pass_both();
    assert_eq!(life(&g, me), 30);
    // I pass with my spell on the stack, and the opponent copies it.
    g.choose(Choice(0));
    cast_one(&mut g, them, COPY.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 31, "only my own cast triggered it");
    assert_eq!(life(&g, them), 21, "their copy gained them 1");
}

#[test]
fn a_copy_i_make_of_the_opponents_spell_triggers_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(them);
    cast_one(&mut g, them, SOOTHE.name);
    // They pass, and their spell waits for an answer from me.
    g.choose(Choice(0));
    cast_one(&mut g, me, COPY.name);
    settle(&mut g);
    assert_eq!(
        life(&g, me),
        20 + 10 + 10 + 1,
        "the copy spell, and the copy I control"
    );
    assert_eq!(life(&g, them), 21);
}

/// In the large layout, copies of a spell that keep the same targets are held as one entry on
/// the stack. Each is a copy all the same (CR 707.10), and each triggers.
#[test]
fn each_copy_triggers_it_when_the_large_layout_holds_alike_copies_as_one_entry() {
    let mut g = game();
    let me = g.me;
    // Each copy is asked for new targets the same way, so the second and third copies keep
    // the first copy's target and join its entry.
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    cast_one(&mut g, me, TAP.name);
    g.pick_object(bear);
    g.pass_both();
    assert_eq!(life(&g, me), 30);
    cast_one(&mut g, me, TRIPLE.name);
    let mut large = g.s.widen();
    let mut x = Scratch::<Large>::new();
    loop {
        match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority && large.stack().is_empty() => {
                break;
            }
            Step::Decide(_) => apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    assert_eq!(
        vellum_kernel::Number::to_i64(large.player(me).life()),
        20 + 10 + 10 + 3 * 10,
        "the tap spell, the copy spell, and each of the three copies"
    );
}

/// A billion alike copies are one entry on the stack in the large layout, and the trigger for
/// them is one batch of a billion: the copies match the trigger once, not once each, so the
/// test finishes in milliseconds where matching each copy would take minutes. The batch and the copies each resolve at once, and the life
/// total counts every trigger.
#[test]
fn a_billion_copies_in_one_entry_trigger_it_as_one_batch_of_a_billion() {
    const COPIES: i64 = 1_000_000_000;
    let mut g = game();
    let me = g.me;
    cast_one(&mut g, me, SOOTHE.name);
    g.pass_both();
    cast_one(&mut g, me, BILLION.name);
    // The copy spell's own trigger resolves, with the copy spell still on the stack.
    g.pass_both();
    assert_eq!(life(&g, me), 40);
    let mut large = g.s.widen();
    let mut x = Scratch::<Large>::new();
    loop {
        match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority && large.stack().is_empty() => {
                break;
            }
            Step::Decide(_) => apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    assert_eq!(
        vellum_kernel::Number::to_i64(large.player(me).life()),
        40 + 1 + COPIES + COPIES * 10,
        "the spell, each copy, and a trigger for each copy"
    );
}

/// A game in which the starting player controls permanents called `names`.
fn controlling(names: &[&str]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for name in names {
        g.give(me, name, Zone::Battlefield);
    }
    g
}

/// CR 603.2d: "determine how many times it should trigger, then that ability triggers that many
/// times." Each permanent that says so adds one, for the cast and for each copy alike.
#[test]
fn a_cast_and_a_copy_each_trigger_it_once_more_for_each_voice() {
    for voices in 0..3 {
        let mut g = game();
        let me = g.me;
        for _ in 0..voices {
            g.give(me, VOICE.name, Zone::Battlefield);
        }
        cast_one(&mut g, me, SOOTHE.name);
        // The triggers of the cast resolve, with the spell still on the stack.
        while g.s.stack().len() > 1 {
            g.pass_both();
        }
        let each = 10 * (1 + voices);
        assert_eq!(life(&g, me), 20 + each, "the cast");
        cast_one(&mut g, me, COPY.name);
        settle(&mut g);
        assert_eq!(
            life(&g, me),
            20 + 3 * each + 1 + 1,
            "the spell, the copy spell and the copy"
        );
    }
}

/// "You casting": an opponent's cast triggers an ability once, and an opponent's Voice does nothing
/// for the abilities of permanents that others control.
#[test]
fn another_players_cast_or_another_players_voice_adds_nothing() {
    let mut g = controlling(&[WATCHER.name, VOICE.name]);
    let (me, them) = (g.me, g.them);
    g.main(them);
    cast_one(&mut g, them, SOOTHE.name);
    settle(&mut g);
    assert_eq!((life(&g, me), life(&g, them)), (30, 21), "their cast");
    g.main(me);
    cast_one(&mut g, me, SOOTHE.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 30 + 20 + 1, "my cast");

    let mut g = controlling(&[WATCHER.name]);
    let (me, them) = (g.me, g.them);
    g.give(them, VOICE.name, Zone::Battlefield);
    cast_one(&mut g, me, SOOTHE.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 20 + 10 + 1);
    g.main(them);
    cast_one(&mut g, them, SOOTHE.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 31 + 10, "their cast, but not their permanent");
}

/// Its filter asks what was cast: a creature spell is neither an instant nor a sorcery.
#[test]
fn casting_a_creature_spell_is_not_the_cause() {
    let mut g = controlling(&[WATCHER.name, VOICE.name]);
    let me = g.me;
    cast_one(&mut g, me, BEAR.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 30);
}

/// CR 701.18b: "To play a card means to play that card as a land or to cast that card as a spell",
/// so casting an instant or sorcery spell causes "whenever you play a card" to trigger.
#[test]
fn playing_a_card_by_casting_it_is_the_cause() {
    let mut g = controlling(&[ACTOR.name, VOICE.name]);
    let me = g.me;
    cast_one(&mut g, me, SOOTHE.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 20 + 20 + 1);
    cast_one(&mut g, me, BEAR.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 41 + 10);
}

/// A spell is put onto the stack by being cast, so the cast causes "whenever a spell or ability is
/// put onto the stack" to trigger. An activated ability is no spell.
#[test]
fn putting_a_spell_onto_the_stack_is_the_cause_and_an_ability_is_not() {
    let mut g = controlling(&[LISTENER.name, VOICE.name]);
    let me = g.me;
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    // The only creature, so each of the two targets it with no question.
    g.give(me, BEAR.name, Zone::Battlefield);
    cast_one(&mut g, me, TAP.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 40);

    let d = g.current();
    let activate = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .find(|opt| matches!(opt, Opt::Activate { slot, .. } if *slot == tapper))
        .expect("an ability to activate");
    g.pick(activate);
    settle(&mut g);
    assert_eq!(life(&g, me), 50);
}

/// How often an ability triggers is decided as it triggers, so a Voice that leaves later takes no
/// trigger off the stack, and the next cast finds none.
#[test]
fn a_voice_that_leaves_changes_only_later_casts() {
    let mut g = game();
    let me = g.me;
    let voice = g.give(me, VOICE.name, Zone::Battlefield);
    cast_one(&mut g, me, SOOTHE.name);
    assert_eq!(g.s.stack().len(), 3, "the spell and two triggers");
    g.s.move_object(&mut Sink::off(), voice, Zone::Graveyard, Place::Top)
        .unwrap();
    settle(&mut g);
    assert_eq!(life(&g, me), 41);
    cast_one(&mut g, me, SOOTHE.name);
    settle(&mut g);
    assert_eq!(life(&g, me), 41 + 10 + 1);
}

/// In the large layout, alike copies are one entry on the stack, and each still triggers the
/// ability an additional time.
#[test]
fn each_alike_copy_in_one_entry_triggers_it_again() {
    let mut g = game();
    let me = g.me;
    g.give(me, VOICE.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    cast_one(&mut g, me, TAP.name);
    g.pick_object(bear);
    while g.s.stack().len() > 1 {
        g.pass_both();
    }
    assert_eq!(life(&g, me), 40);
    cast_one(&mut g, me, TRIPLE.name);
    let mut large = g.s.widen();
    let mut x = Scratch::<Large>::new();
    loop {
        match next(&mut large, &g.t, &mut x, &mut Replay) {
            Step::Decide(d) if d.kind == DecisionKind::Priority && large.stack().is_empty() => {
                break;
            }
            Step::Decide(_) => apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    assert_eq!(
        vellum_kernel::Number::to_i64(large.player(me).life()),
        40 + 20 + 3 * 20,
        "the copy spell, and each of the three copies"
    );
}
