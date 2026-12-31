//! Durations bound to the source of the effect ("for as long as this creature remains on the
//! battlefield", "for as long as you control this creature", "for as long as this artifact
//! remains tapped"; see CR 611.2b) and "until end of combat" (see CR 500.5a), shown with test
//! cards that have Sower of Temptation's, Icefall Regent's and Kill Switch's abilities.

use vellum_card::effect::build::{modify, sequence, target};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, Duration, Effect, Face, Governed, Modification,
    ObjectAbility, Objects, Players, RuleChange, SourceBound, TargetSpec, Types, When,
};

use super::LAND;
use super::cast::{Game, index_of, object_index};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// A permanent card of the test pool: a 1/1 creature, or an artifact with no power.
macro_rules! permanent {
    ($name:expr, $types:expr, $abilities:expr $(,)?) => {
        CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: $types,
                power: match $types {
                    Types::ARTIFACT => None,
                    _ => Some(1),
                },
                toughness: match $types {
                    Types::ARTIFACT => None,
                    _ => Some(1),
                },
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: &[],
        }
    };
}

mod odd_spans;

const CREATURE: &[TargetSpec] = &[TargetSpec::creature()];

/// "{T}: Gain control of target creature for as long as this creature remains on the
/// battlefield." (Sower of Temptation's, activated.)
static THIEF: CardDef = permanent!(
    "Test Thief",
    Types::CREATURE,
    &[Ability::activated(Cost::TAP).targeting(CREATURE).effect(
        &const {
            modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::REMAINS),
            )
        }
    )],
);

static BINDS: [Effect; 2] = [
    modify(
        target(),
        &[Modification::ModifyPt(1, 1)],
        Duration::WhileSource(SourceBound::REMAINS),
    ),
    modify(
        target(),
        &[Modification::Control],
        Duration::WhileSource(SourceBound::REMAINS),
    ),
];

/// "{T}: Target creature gets +1/+1 and you gain control of it for as long as this creature
/// remains on the battlefield": two effects one source holds.
static BINDER: CardDef = permanent!(
    "Test Binder",
    Types::CREATURE,
    &[Ability::activated(Cost::TAP)
        .targeting(CREATURE)
        .effect(&const { sequence(&BINDS) })],
);

/// Icefall Regent's lock: "That creature doesn't untap during its controller's untap step".
static LOCK_TARGET: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapInUntapStep(Objects::Target(vellum_card::SpecIx::new(0))),
    when: When::Never,
};

static LOCKS_TARGET: [Effect; 2] = [
    Effect::Tap(target()),
    Effect::ChangeRule {
        rule: &LOCK_TARGET,
        duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
    },
];

/// "{T}: Tap target creature. That creature doesn't untap during its controller's untap step
/// for as long as you control this creature." (Icefall Regent's, activated.)
static WARDEN: CardDef = permanent!(
    "Test Warden",
    Types::CREATURE,
    &[Ability::activated(Cost::TAP)
        .targeting(CREATURE)
        .effect(&const { sequence(&LOCKS_TARGET) })],
);

/// Every other artifact.
const OTHER_ARTIFACTS: Objects = Objects::Other(&Objects::All {
    zone: vellum_card::Zone::Battlefield,
    filter: Filter::Types(Types::ARTIFACT),
});

/// Kill Switch's lock: "They don't untap during their controllers' untap steps".
static LOCK_ARTIFACTS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapInUntapStep(OTHER_ARTIFACTS),
    when: When::Never,
};

static LOCKS_ARTIFACTS: [Effect; 2] = [
    Effect::Tap(OTHER_ARTIFACTS),
    Effect::ChangeRule {
        rule: &LOCK_ARTIFACTS,
        duration: Duration::WhileSource(SourceBound::TAPPED),
    },
];

/// "{T}: Tap all other artifacts. They don't untap during their controllers' untap steps for
/// as long as this artifact remains tapped." (Kill Switch's, without its {2}.)
static SWITCH: CardDef = permanent!(
    "Test Switch",
    Types::ARTIFACT,
    &[Ability::activated(Cost::TAP).effect(&const { sequence(&LOCKS_ARTIFACTS) })],
);

/// "{T}: Target creature gets +2/+0 until end of combat."
static RALLIER: CardDef = permanent!(
    "Test Rallier",
    Types::CREATURE,
    &[Ability::activated(Cost::TAP).targeting(CREATURE).effect(
        &const {
            modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfCombat,
            )
        }
    )],
);

static PLAIN: CardDef = permanent!("Test Plain", Types::CREATURE, &[]);
static TRINKET: CardDef = permanent!("Test Trinket", Types::ARTIFACT, &[]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &THIEF, &BINDER, &WARDEN, &SWITCH, &RALLIER, &PLAIN, &TRINKET,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (14, LAND.name),
            (2, THIEF.name),
            (1, BINDER.name),
            (2, WARDEN.name),
            (1, SWITCH.name),
            (1, RALLIER.name),
            (3, PLAIN.name),
            (3, TRINKET.name),
        ],
        Profile::EXACT,
    )
}

/// `player` activates the ability of `source`, choosing `at` as its target if it has one;
/// `respond` runs while it waits on the stack, then both players pass until it resolves.
fn activate_with(
    g: &mut Game,
    player: Seat,
    source: Slot,
    at: Option<Slot>,
    respond: impl FnOnce(&mut Game),
) {
    if g.s.turn().active() != player || g.s.turn().step() != TurnStep::PrecombatMain {
        g.main(player);
    }
    // Copies of a card alike on the battlefield are offered as one: activate the one offered.
    let d = g.current();
    let name = g.s.definition_name(&g.t, source).to_owned();
    let choice = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. })
                if slot == source || g.s.definition_name(&g.t, slot) == name)
        })
        .unwrap_or_else(|| panic!("{name} offers no activation in {d:?}"));
    g.choose(choice);
    if let Some(at) = at {
        loop {
            let d = g.current();
            if d.kind == DecisionKind::Priority {
                break;
            }
            g.choose(object_index(&d, at).unwrap_or(Choice(0)));
        }
    }
    respond(g);
    g.pass_both();
    assert!(g.s.stack().is_empty());
}

fn activate(g: &mut Game, player: Seat, source: Slot, at: Option<Slot>) {
    activate_with(g, player, source, at, |_| {});
}

/// The state-based checks run, as before any player receives priority.
fn check(g: &mut Game) {
    g.decide();
}

/// Moves the permanent in `slot` to its owner's graveyard, as a removal spell would.
fn remove(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
    check(g);
}

/// Passes until it is `active`'s turn, in their precombat main phase, with priority and an
/// empty stack.
fn advance(g: &mut Game, active: Seat) {
    loop {
        let d = g.decide();
        if g.s.turn().active() == active
            && g.s.turn().step() == TurnStep::PrecombatMain
            && g.s.stack().is_empty()
            && d.kind == DecisionKind::Priority
        {
            return;
        }
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

fn tapped(g: &Game, slot: Slot) -> bool {
    g.s.object(slot).is_tapped()
}

#[test]
fn a_game_with_a_bound_duration_has_the_capability() {
    static MANA_EOC: CardDef = CardDef {
        name: "Test Combat Mana",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::INSTANT,
            abilities: &[Ability::spell().effect(&Effect::ChangeMana {
                change: &vellum_card::ManaChange::Adds {
                    tapped: vellum_card::Tapped::A(Filter::Types(Types::LAND)),
                    added: vellum_card::Added::AnyColor(1),
                    produced: None,
                },
                duration: Duration::EndOfCombat,
            })],
            ..Face::EMPTY
        }],
        ..LAND
    };
    static TABLE: CardTable = CardTable::new(&[&LAND, &MANA_EOC]);
    let g = game();
    assert!(g.t.can(Capability::BoundDurations));
    let g = Game::with(&CARDS, &[(30, LAND.name), (10, PLAIN.name)], Profile::EXACT);
    assert!(!g.t.can(Capability::BoundDurations), "no card has one");

    let g = Game::with(
        &TABLE,
        &[(30, LAND.name), (4, MANA_EOC.name)],
        Profile::EXACT,
    );
    assert!(
        g.t.can(Capability::BoundDurations),
        "ChangeMana until end of combat sets BoundDurations"
    );
}

#[test]
fn control_lasts_while_the_source_remains_and_ends_as_it_leaves() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, THIEF.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, thief, Some(creature));
    assert_eq!(g.s.controller(creature), me);
    assert_eq!(g.s.effects().len(), 1);
    remove(&mut g, thief);
    assert_eq!(g.s.controller(creature), them);
    assert!(g.s.effects().is_empty(), "the effect ended with its source");
}

#[test]
fn a_source_that_leaves_before_the_ability_resolves_starts_nothing() {
    // See CR 611.2b: the duration never starts, so the effect does nothing.
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, THIEF.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate_with(&mut g, me, thief, Some(creature), |g| {
        g.s.move_object(&mut Sink::off(), thief, Zone::Graveyard, Place::Top)
            .unwrap();
    });
    assert_eq!(g.s.controller(creature), them);
    assert!(g.s.effects().is_empty());
}

#[test]
fn control_stays_when_another_player_gains_control_of_the_source() {
    // The Sower of Temptation ruling: only the source remaining on the battlefield matters.
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, THIEF.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, thief, Some(creature));
    g.s.board().set_controller(thief, them);
    check(&mut g);
    assert_eq!(g.s.controller(thief), them);
    assert_eq!(g.s.controller(creature), me);
}

#[test]
fn two_sources_steal_apart() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(me, THIEF.name, Zone::Battlefield);
    let second = g.give(me, THIEF.name, Zone::Battlefield);
    let a = g.give(them, PLAIN.name, Zone::Battlefield);
    let b = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, first, Some(a));
    activate(&mut g, me, second, Some(b));
    assert_eq!((g.s.controller(a), g.s.controller(b)), (me, me));
    remove(&mut g, first);
    assert_eq!((g.s.controller(a), g.s.controller(b)), (them, me));
}

#[test]
fn two_effects_one_source_holds_end_together() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let binder = g.give(me, BINDER.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, binder, Some(creature));
    assert_eq!(g.s.controller(creature), me);
    assert_eq!(g.s.power(&g.t, creature), 2);
    remove(&mut g, binder);
    assert_eq!(g.s.controller(creature), them);
    assert_eq!(g.s.power(&g.t, creature), 1);
    assert!(g.s.effects().is_empty());
}

#[test]
fn a_locked_creature_stays_tapped_while_you_control_the_source() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let warden = g.give(me, WARDEN.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, warden, Some(creature));
    assert!(tapped(&g, creature));
    advance(&mut g, them);
    assert!(tapped(&g, creature), "its untap step leaves it tapped");
    advance(&mut g, me);
    advance(&mut g, them);
    assert!(tapped(&g, creature), "and the next one too");
    // The source leaving ends the lock: the next untap step untaps it.
    remove(&mut g, warden);
    advance(&mut g, me);
    advance(&mut g, them);
    assert!(!tapped(&g, creature));
}

#[test]
fn a_lock_ends_for_good_once_another_player_controls_the_source() {
    // The Icefall Regent ruling: getting the source back does not start the lock again.
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let warden = g.give(me, WARDEN.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, warden, Some(creature));
    g.s.board().set_controller(warden, them);
    check(&mut g);
    assert!(g.s.effects().is_empty(), "the lock ended");
    g.s.board().set_controller(warden, me);
    check(&mut g);
    advance(&mut g, them);
    assert!(!tapped(&g, creature));
}

#[test]
fn a_lock_holds_on_a_creature_whose_controller_changes() {
    // The Icefall Regent ruling: the lock is on the creature, whoever controls it.
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let warden = g.give(me, WARDEN.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, warden, Some(creature));
    g.s.board().set_controller(creature, me);
    check(&mut g);
    advance(&mut g, them);
    advance(&mut g, me);
    assert!(
        tapped(&g, creature),
        "its new controller's untap step leaves it tapped"
    );
}

#[test]
fn a_creature_locked_by_two_sources_untaps_only_after_both_end() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(me, WARDEN.name, Zone::Battlefield);
    let second = g.give(me, WARDEN.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, first, Some(creature));
    // Two untapped copies are offered as one, so either may have been the one activated.
    let (first, second) = if tapped(&g, first) {
        (first, second)
    } else {
        (second, first)
    };
    activate(&mut g, me, second, Some(creature));
    remove(&mut g, first);
    advance(&mut g, them);
    assert!(tapped(&g, creature), "the second lock holds");
    remove(&mut g, second);
    advance(&mut g, me);
    advance(&mut g, them);
    assert!(!tapped(&g, creature));
}

#[test]
fn every_other_artifact_stays_tapped_while_the_switch_stays_tapped() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let switch = g.give(me, SWITCH.name, Zone::Battlefield);
    let mine = g.give(me, TRINKET.name, Zone::Battlefield);
    let theirs = g.give(them, TRINKET.name, Zone::Battlefield);
    // Kill Switch's ruling: one that was tapped already is locked too.
    g.s.board().set_tapped(theirs, true);
    activate(&mut g, me, switch, None);
    assert!(tapped(&g, mine) && tapped(&g, theirs));
    // One that enters afterwards is not affected.
    let late = g.give(them, TRINKET.name, Zone::Battlefield);
    g.s.board().set_tapped(late, true);
    advance(&mut g, them);
    assert!(tapped(&g, theirs));
    assert!(!tapped(&g, late), "it was not one of the artifacts tapped");
    // The switch and the artifact it locks untap together in its controller's untap step:
    // the lock still holds in that step (see CR 502.3), and ends at the next check.
    advance(&mut g, me);
    assert!(!tapped(&g, switch));
    assert!(tapped(&g, mine), "untaps are simultaneous");
    advance(&mut g, them);
    assert!(!tapped(&g, theirs));
    advance(&mut g, me);
    assert!(!tapped(&g, mine));
}

#[test]
fn a_switch_untapped_in_response_taps_but_locks_nothing() {
    // The duration, "for as long as this artifact remains tapped", never starts (see CR
    // 611.2b).
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let switch = g.give(me, SWITCH.name, Zone::Battlefield);
    let theirs = g.give(them, TRINKET.name, Zone::Battlefield);
    activate_with(&mut g, me, switch, None, |g| {
        g.s.board().set_tapped(switch, false);
    });
    assert!(tapped(&g, theirs), "the tap still happens");
    assert!(g.s.effects().is_empty(), "the lock never started");
    advance(&mut g, them);
    assert!(!tapped(&g, theirs));
}

#[test]
fn a_switch_untapped_later_ends_the_lock_at_the_next_check() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let switch = g.give(me, SWITCH.name, Zone::Battlefield);
    let theirs = g.give(them, TRINKET.name, Zone::Battlefield);
    activate(&mut g, me, switch, None);
    assert!(!g.s.effects().is_empty());
    g.s.board().set_tapped(switch, false);
    check(&mut g);
    assert!(g.s.effects().is_empty());
    advance(&mut g, them);
    assert!(!tapped(&g, theirs));
}

/// `me`'s rallier gives `creature` +2/+0 until end of combat in `me`'s beginning of combat.
fn rally_in_combat(g: &mut Game, me: Seat, rallier: Slot, creature: Slot) {
    g.at(me, TurnStep::BeginningOfCombat);
    let d = g.current();
    let activate = Opt::Activate {
        slot: rallier,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    };
    g.choose(index_of(&d, activate).unwrap());
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        g.choose(object_index(&d, creature).unwrap_or(Choice(0)));
    }
    g.pass_both();
    assert_eq!(g.s.power(&g.t, creature), 3);
}

#[test]
fn until_end_of_combat_ends_as_a_combat_with_no_attackers_ends() {
    let mut g = game();
    let me = g.me;
    let rallier = g.give(me, RALLIER.name, Zone::Battlefield);
    let creature = g.give(me, PLAIN.name, Zone::Battlefield);
    rally_in_combat(&mut g, me, rallier, creature);
    // No creature attacks: the combat's remaining steps are skipped, and the phase ends.
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && d.kind == DecisionKind::Priority {
            break;
        }
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.pick(Opt::Done);
        }
    }
    assert_eq!(g.s.power(&g.t, creature), 1);
    assert!(g.s.effects().is_empty());
}

#[test]
fn until_end_of_combat_ends_as_the_turn_ends_early_in_combat() {
    let mut g = game();
    let me = g.me;
    let rallier = g.give(me, RALLIER.name, Zone::Battlefield);
    let creature = g.give(me, PLAIN.name, Zone::Battlefield);
    rally_in_combat(&mut g, me, rallier, creature);
    let them = g.them;
    advance(&mut g, them);
    assert_eq!(g.s.power(&g.t, creature), 1);
}

/// Keeps `creature` through `thief_controller`'s next untap step so it loses summoning sickness,
/// then advances to `owner`'s precombat main phase.
fn keep_until_owners_turn(g: &mut Game, thief_controller: Seat, owner: Seat, creature: Slot) {
    assert_eq!(g.s.controller(creature), thief_controller);
    assert!(g.s.object(creature).is_summoning_sick());
    advance(g, owner);
    advance(g, thief_controller);
    assert!(
        !g.s.object(creature).is_summoning_sick(),
        "continuously controlled since the thief's turn began"
    );
    advance(g, owner);
    assert_eq!(g.s.controller(creature), thief_controller);
}

#[test]
fn a_creature_returned_when_while_source_ends_is_newly_controlled() {
    // Only THIEF is in the deck, so no other card supplies StaticControl.
    let mut g = Game::with(
        &CARDS,
        &[(30, LAND.name), (2, THIEF.name), (4, PLAIN.name)],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, THIEF.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, thief, Some(creature));
    keep_until_owners_turn(&mut g, me, them, creature);
    remove(&mut g, thief);
    assert_eq!(g.s.controller(creature), them);
    assert!(
        g.s.object(creature).is_summoning_sick(),
        "CR 302.6: not controlled continuously since this turn began"
    );
}

#[test]
fn a_creature_returned_when_source_loses_control_is_newly_controlled() {
    static CONTROL_THIEF: CardDef = permanent!(
        "Test Control Thief",
        Types::CREATURE,
        &[Ability::activated(Cost::TAP).targeting(CREATURE).effect(
            &const {
                modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                )
            }
        )],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &CONTROL_THIEF, &PLAIN]);
    let mut g = Game::with(
        &TABLE,
        &[(30, LAND.name), (2, CONTROL_THIEF.name), (4, PLAIN.name)],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, CONTROL_THIEF.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    activate(&mut g, me, thief, Some(creature));
    keep_until_owners_turn(&mut g, me, them, creature);
    // Changing the thief's controller ends the effect inside before_state_actions.
    g.s.board().set_controller(thief, them);
    check(&mut g);
    assert_eq!(g.s.controller(creature), them);
    assert!(
        g.s.object(creature).is_summoning_sick(),
        "CR 302.6: not controlled continuously since this turn began"
    );
}

#[test]
fn a_creature_returned_when_while_attached_ends_is_newly_controlled() {
    static AURA_THIEF: CardDef = CardDef {
        name: "Test Aura Thief",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .subtypes(vellum_card::Subtypes::of(&[vellum_card::Subtype::Aura]))
            .abilities(&[Ability::activated(Cost::NONE).targeting(CREATURE).effect(
                &const {
                    modify(
                        target(),
                        &[Modification::Control],
                        Duration::WhileAttachedToIt(&Objects::This),
                    )
                },
            )])],
        tokens: &[],
    };
    static TABLE: CardTable = CardTable::new(&[&LAND, &AURA_THIEF, &PLAIN]);
    let mut g = Game::with(
        &TABLE,
        &[(30, LAND.name), (2, AURA_THIEF.name), (4, PLAIN.name)],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    let aura = g.give(me, AURA_THIEF.name, Zone::Battlefield);
    g.s.board().attach(aura, creature);
    activate(&mut g, me, aura, Some(creature));
    keep_until_owners_turn(&mut g, me, them, creature);
    remove(&mut g, aura);
    assert_eq!(g.s.controller(creature), them);
    assert!(
        g.s.object(creature).is_summoning_sick(),
        "CR 302.6: not controlled continuously since this turn began"
    );
}

#[test]
fn a_creature_returned_when_while_affected_has_ends_is_newly_controlled() {
    static COUNTER_THIEF: CardDef = permanent!(
        "Test Counter Thief",
        Types::CREATURE,
        &[Ability::activated(Cost::TAP).targeting(CREATURE).effect(
            &const {
                modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileAffectedHas(vellum_card::CounterKind::Luck),
                )
            }
        )],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &COUNTER_THIEF, &PLAIN]);
    let mut g = Game::with(
        &TABLE,
        &[(30, LAND.name), (2, COUNTER_THIEF.name), (4, PLAIN.name)],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, COUNTER_THIEF.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    let at = g.s.current(g.s.object_ref(creature)).unwrap();
    g.s.add_counters(at, vellum_card::CounterKind::Luck, 1, false)
        .unwrap();
    activate(&mut g, me, thief, Some(creature));
    keep_until_owners_turn(&mut g, me, them, creature);
    let at = g.s.current(g.s.object_ref(creature)).unwrap();
    let _ =
        g.s.remove_counters(at, vellum_card::CounterKind::Luck, 1, false);
    check(&mut g);
    assert_eq!(g.s.controller(creature), them);
    assert!(
        g.s.object(creature).is_summoning_sick(),
        "CR 302.6: not controlled continuously since this turn began"
    );
}

#[test]
fn a_creature_returned_when_while_affected_matches_ends_is_newly_controlled() {
    static ENCHANTED_THIEF: CardDef = permanent!(
        "Test Enchanted Thief",
        Types::CREATURE,
        &[Ability::activated(Cost::TAP).targeting(CREATURE).effect(
            &const {
                modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileAffectedMatches(&Filter::Enchanted { ours: false }),
                )
            }
        )],
    );
    static AURA: CardDef = CardDef {
        name: "Test Plain Aura",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .subtypes(vellum_card::Subtypes::of(&[vellum_card::Subtype::Aura]))
            .abilities(&[Ability::spell().targeting(CREATURE)])],
        tokens: &[],
    };
    static TABLE: CardTable = CardTable::new(&[&LAND, &ENCHANTED_THIEF, &AURA, &PLAIN]);
    let mut g = Game::with(
        &TABLE,
        &[
            (30, LAND.name),
            (2, ENCHANTED_THIEF.name),
            (2, AURA.name),
            (4, PLAIN.name),
        ],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, ENCHANTED_THIEF.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    let aura = g.give(me, AURA.name, Zone::Battlefield);
    g.s.board().attach(aura, creature);
    activate(&mut g, me, thief, Some(creature));
    keep_until_owners_turn(&mut g, me, them, creature);
    remove(&mut g, aura);
    assert_eq!(g.s.controller(creature), them);
    assert!(
        g.s.object(creature).is_summoning_sick(),
        "CR 302.6: not controlled continuously since this turn began"
    );
}

#[test]
fn non_control_bound_durations_do_not_require_static_control() {
    let g = Game::with(
        &CARDS,
        &[
            (24, LAND.name),
            (2, WARDEN.name),
            (2, SWITCH.name),
            (2, RALLIER.name),
            (4, PLAIN.name),
            (4, TRINKET.name),
        ],
        Profile::EXACT,
    );
    assert!(g.t.can(Capability::BoundDurations));
    assert!(
        !g.t.can(Capability::StaticControl),
        "durations that do not change control should not pay for control-change checks"
    );
}
