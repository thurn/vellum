//! "Whenever a player chooses one or more targets" ([`TriggerEvent::ChoosesTargets`]), once for
//! each spell or ability, and "the player who reveals the card with the greatest mana value may
//! change the target or targets" ([`StackEffect::RetargetByGreatestReveal`]).
//!
//! [`TriggerEvent::ChoosesTargets`]: vellum_card::TriggerEvent::ChoosesTargets

use vellum_card::prelude::{
    Ability, Amount, CardDef, Cost, Effect, Face, Filter, Keywords, ManaCost, Objects, Players,
    StackEffect, TargetChange, TargetKind, TargetSpec, Trigger, Types, card, counter, gain_life,
    sequence, target, you,
};
use vellum_card::{ObjectAbility, SpecIx};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::Purpose;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile};

const ANY_CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));

const fn instant(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(abilities)
}

/// "Whenever a player chooses one or more targets, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Target Watcher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::CHOOSES_TARGETS).effect(&gain_life(you(), 1))])],
);
/// Psychic Battle's ability.
static BATTLE: CardDef = card(
    "Test Battle",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::CHOOSES_TARGETS).effect(&Effect::OnStack(
                StackEffect::RetargetByGreatestReveal {
                    of: Objects::TriggeredOn,
                    silent: &Filter::Named("Test Battle"),
                },
            )),
        ])],
);

const CREATURE: Face = Face::EMPTY
    .cost(ManaCost::NONE)
    .types(Types::CREATURE)
    .power_toughness(1, 5);
static ONE: CardDef = card("Test Battle One", &[CREATURE]);
static TWO: CardDef = card("Test Battle Two", &[CREATURE]);
static HEXPROOF: CardDef = card(
    "Test Battle Hexproof",
    &[CREATURE.keywords(Keywords::HEXPROOF)],
);
/// Cards to reveal, of mana value 3 and 5.
static CHEAP: CardDef = card(
    "Test Battle Cheap",
    &[Face::EMPTY
        .cost(ManaCost::generic(3))
        .types(Types::ARTIFACT)],
);
static DEAR: CardDef = card(
    "Test Battle Dear",
    &[Face::EMPTY
        .cost(ManaCost::generic(5))
        .types(Types::ARTIFACT)],
);

static TAP: CardDef = card(
    "Test Battle Tap",
    &[instant(&[Ability::spell()
        .target(&ANY_CREATURE)
        .effect(&Effect::Tap(target()))])],
);
/// "Tap target creature. Untap target creature."
static BOTH: CardDef = card(
    "Test Battle Both",
    &[instant(&[Ability::spell()
        .targeting(&[ANY_CREATURE, ANY_CREATURE])
        .effect(&sequence(&[
            Effect::Tap(Objects::Target(SpecIx::new(0))),
            Effect::Untap(Objects::Target(SpecIx::new(1))),
        ]))])],
);
/// "You gain 1 life", with no target.
static SOOTHE: CardDef = card(
    "Test Battle Soothe",
    &[instant(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// "Copy target spell. You may choose new targets for the copy."
static FORK: CardDef = card(
    "Test Battle Fork",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
        .effect(&Effect::CopySpell {
            spells: target(),
            count: Amount::Fixed(1),
            except: None,
            new_targets: true,
            controller: Players::You,
        })])],
);
/// "You may choose new targets for target spell."
static SWERVE: CardDef = card(
    "Test Battle Swerve",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChooseNew,
        }))])],
);
/// "Counter target spell."
static NEGATE: CardDef = card(
    "Test Battle Negate",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
        .effect(&counter(target()))])],
);
/// "{0}: Tap target creature."
static TAPPER: CardDef = card(
    "Test Battle Tapper",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&ANY_CREATURE)
            .effect(&Effect::Tap(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WATCHER, &BATTLE, &ONE, &TWO, &HEXPROOF, &CHEAP, &DEAR, &TAP, &BOTH, &SOOTHE, &FORK,
    &SWERVE, &TAPPER, &NEGATE,
]);
const DECK: &Decklist = &[
    (9, LAND.name),
    (2, WATCHER.name),
    (2, BATTLE.name),
    (1, ONE.name),
    (1, TWO.name),
    (1, HEXPROOF.name),
    (3, CHEAP.name),
    (3, DEAR.name),
    (2, TAP.name),
    (1, BOTH.name),
    (1, SOOTHE.name),
    (1, FORK.name),
    (1, SWERVE.name),
    (1, TAPPER.name),
    (1, NEGATE.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g
}

fn put(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    let slot = g.give(player, def.name, Zone::Battlefield);
    g.current();
    slot
}

/// Puts a `def` of `player`'s on top of their library.
fn on_top(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    let slot = g.give(player, def.name, Zone::Hand);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        Zone::Library,
        Place::Top,
    )
    .unwrap();
    assert_eq!(g.s.library(player).last(), Some(&slot));
    slot
}

fn offers(d: &Decision, slot: Slot) -> bool {
    object_index(d, slot).is_some() || index_of(d, Opt::Object(slot)).is_some()
}

fn answer(g: &mut Game, slot: Slot) {
    let d = g.current();
    let choice = object_index(&d, slot).or_else(|| index_of(&d, Opt::Object(slot)));
    g.choose(choice.unwrap_or_else(|| panic!("{slot} not offered in {d:?}")));
}

/// Casts a `def` of `player`'s, choosing `at` in turn, up to the next time a player has priority.
fn cast_at(g: &mut Game, player: Seat, def: &CardDef, at: &[Slot]) -> Slot {
    let spell = g.give(player, def.name, Zone::Hand);
    g.pick(cast(spell));
    for &slot in at {
        // The engine chooses a lone legal target itself.
        if g.current().kind == DecisionKind::Target {
            answer(g, slot);
        }
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    spell
}

fn aim(g: &Game, place: usize) -> Vec<Option<Slot>> {
    (g.s.stack()[place].targets.as_slice().iter())
        .map(|t| t.as_object().map(|r| r.slot))
        .collect()
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// The abilities waiting on the stack above `spells` spells.
fn triggered(g: &Game, spells: usize) -> usize {
    g.s.stack().len() - spells
}

#[test]
fn one_event_for_a_spell_with_two_targets_and_none_for_one_with_no_target() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, me, &WATCHER);
    let one = put(&mut g, them, &ONE);
    let two = put(&mut g, them, &TWO);
    cast_at(&mut g, me, &BOTH, &[one, two]);
    assert_eq!(triggered(&g, 1), 1);
    g.pass_both();
    g.pass_both();
    cast_at(&mut g, me, &SOOTHE, &[]);
    assert_eq!(triggered(&g, 1), 0);
}

#[test]
fn an_opponents_ability_triggers_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, them, &WATCHER);
    let one = put(&mut g, them, &ONE);
    let tapper = put(&mut g, me, &TAPPER);
    let before = life(&g, them);
    g.pick(Opt::Activate {
        slot: tapper,
        ability: ObjectAbility::own(0),
    });
    assert_eq!(aim(&g, 0), [Some(one)]);
    assert_eq!(triggered(&g, 1), 1);
    g.pass_both();
    assert_eq!(life(&g, them), before + 1);
}

#[test]
fn a_copy_triggers_it_only_if_new_targets_are_chosen() {
    for change in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        put(&mut g, me, &WATCHER);
        let one = put(&mut g, them, &ONE);
        let two = put(&mut g, them, &TWO);
        let tap = cast_at(&mut g, me, &TAP, &[one]);
        g.pass_both();
        cast_at(&mut g, me, &FORK, &[tap]);
        g.pass_both();
        assert_eq!(g.s.stack().len(), 2, "both triggers have resolved");
        g.pass_both();
        assert_eq!(g.current().prompt.purpose, Purpose::Retarget);
        answer(&mut g, if change { two } else { one });
        g.current();
        assert_eq!(triggered(&g, 2), usize::from(change));
    }
}

#[test]
fn a_change_of_targets_triggers_it_only_if_one_changes() {
    for change in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        put(&mut g, me, &WATCHER);
        let one = put(&mut g, them, &ONE);
        let two = put(&mut g, them, &TWO);
        let tap = cast_at(&mut g, me, &TAP, &[one]);
        g.pass_both();
        cast_at(&mut g, me, &SWERVE, &[tap]);
        g.pass_both();
        g.pass_both();
        assert_eq!(g.current().prompt.purpose, Purpose::Retarget);
        answer(&mut g, if change { two } else { one });
        g.current();
        assert_eq!(triggered(&g, 1), usize::from(change));
    }
}

/// `me` taps the first of two creatures under one Battle of `me`'s, with these cards on top of the
/// libraries, and the trigger resolves.
fn battle(mine: &CardDef, theirs: &CardDef) -> (Game, [Slot; 2]) {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, me, &BATTLE);
    let one = put(&mut g, them, &ONE);
    let two = put(&mut g, them, &TWO);
    on_top(&mut g, me, mine);
    on_top(&mut g, them, theirs);
    cast_at(&mut g, me, &TAP, &[one]);
    g.pass_both();
    (g, [one, two])
}

#[test]
fn whoever_reveals_the_greatest_may_change_the_target() {
    for (mine, theirs, mine_wins) in [(&DEAR, &CHEAP, true), (&LAND, &CHEAP, false)] {
        let (mut g, [one, two]) = battle(mine, theirs);
        let (me, them) = (g.me, g.them);
        let d = g.current();
        assert_eq!(d.prompt.purpose, Purpose::Retarget);
        assert_eq!(d.player, if mine_wins { me } else { them });
        assert!(offers(&d, one) && offers(&d, two), "it may be kept: {d:?}");
        answer(&mut g, two);
        assert_eq!(aim(&g, 0), [Some(two)]);
        g.current();
        assert_eq!(triggered(&g, 1), 0, "its own change does not trigger it");
        for (player, def) in [(me, mine), (them, theirs)] {
            let top = *g.s.library(player).last().unwrap();
            assert_eq!(g.s.definition_name(&g.t, top), def.name, "it stays on top");
        }
    }
}

#[test]
fn a_tie_changes_nothing() {
    let (mut g, [one, _]) = battle(&CHEAP, &CHEAP);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(aim(&g, 0), [Some(one)]);
}

#[test]
fn a_player_with_no_library_reveals_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, me, &BATTLE);
    let one = put(&mut g, them, &ONE);
    put(&mut g, them, &TWO);
    cast_at(&mut g, me, &TAP, &[one]);
    for slot in g.s.library(them).to_vec() {
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            Zone::Exile,
            Place::Top,
        )
        .unwrap();
    }
    on_top(&mut g, me, &LAND);
    g.pass_both();
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Retarget, me));
}

#[test]
fn a_target_must_be_legal_for_the_spells_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, me, &BATTLE);
    let one = put(&mut g, them, &ONE);
    let two = put(&mut g, them, &TWO);
    // Its controller could target it, but the spell is `me`'s.
    let hexproof = put(&mut g, them, &HEXPROOF);
    on_top(&mut g, me, &CHEAP);
    on_top(&mut g, them, &DEAR);
    cast_at(&mut g, me, &TAP, &[one]);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.player, them);
    assert!(offers(&d, two) && !offers(&d, hexproof), "{d:?}");
}

#[test]
fn a_spell_that_has_left_changes_nothing_and_the_cards_are_still_revealed() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, me, &BATTLE);
    let one = put(&mut g, them, &ONE);
    put(&mut g, them, &TWO);
    on_top(&mut g, me, &DEAR);
    on_top(&mut g, them, &CHEAP);
    let tap = cast_at(&mut g, me, &TAP, &[one]);
    // The counterspell has no other target, so its own Battle changes nothing.
    cast_at(&mut g, me, &NEGATE, &[tap]);
    g.pass_both();
    g.pass_both();
    assert_eq!(
        g.s.stack().len(),
        1,
        "the ability about the countered spell"
    );
    let top = on_top(&mut g, me, &DEAR);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(g.s.stack().is_empty());
    assert!(g.s.known_to_all(top), "it was revealed");
}

#[test]
fn two_of_them_each_trigger_once_and_other_abilities_see_the_change() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, me, &BATTLE);
    put(&mut g, them, &BATTLE);
    let one = put(&mut g, them, &ONE);
    let two = put(&mut g, them, &TWO);
    on_top(&mut g, me, &DEAR);
    on_top(&mut g, them, &CHEAP);
    cast_at(&mut g, me, &TAP, &[one]);
    assert_eq!(triggered(&g, 1), 2);
    put(&mut g, them, &WATCHER);
    g.pass_both();
    answer(&mut g, two);
    g.current();
    // The other Battle's ability, and the watcher's of the change.
    assert_eq!(triggered(&g, 1), 2);
    g.pass_both();
    g.pass_both();
    assert_eq!(g.current().prompt.purpose, Purpose::Retarget);
    answer(&mut g, two);
    assert_eq!(aim(&g, 0), [Some(two)]);
}
