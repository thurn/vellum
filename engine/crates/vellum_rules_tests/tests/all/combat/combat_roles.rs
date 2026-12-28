//! Blocking and blocked creatures as filters ([CR 509.1g], [CR 509.1h]), with test-only
//! cards: a blocker stays blocking through both combat damage steps, an attacker stays blocked
//! when its blocker leaves, a creature removed from combat has neither role ([CR 506.4]), and
//! no creature has one after combat.
//!
//! [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
//! [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
//! [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h

use vellum_card::effect::build::{destroy, modify, target};
use vellum_card::{Duration, Modification, Words};

use super::{Game, KNIGHT, OGRE, SPIDER, options, stop_at_turn};
use crate::facade::card::{Ability, CardDef, Cost, Face, ObjectAbility, TargetSpec, Types};
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, Profile, TurnStep};
use vellum_kernel::format::Format;

static BLOCKING_CREATURE: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Blocking,
]));

/// A land that taps to destroy target blocking creature, or to gain control of target
/// creature until end of turn, or to destroy target creature.
pub(super) static LAND: CardDef = vellum_card::card(
    "Test Combat Role Land",
    &[Face::EMPTY.types(Types::LAND).abilities(&[
        Ability::activated(Cost::TAP)
            .target(&BLOCKING_CREATURE)
            .effect(&destroy(target())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
    ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &OGRE, &KNIGHT, &SPIDER]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (16, OGRE.name),
    (16, KNIGHT.name),
    (16, SPIDER.name),
];

const ATTACKING_OR_BLOCKING: Filter = Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]);

fn passes(g: &Game, filter: Filter, slot: Slot) -> bool {
    filter.matches(&g.s, &g.t, slot, g.attacker, &Words::NONE)
}

/// `attacker` of the active player's attacks, and the defending player's `blocker` blocks it
/// if there is one. The game stops at the active player's priority in `step`.
fn combat(attacker: &str, blocker: Option<&str>, bystander: &str, step: TurnStep) -> Fight {
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    combat_of(table, attacker, blocker, bystander, step)
}

/// [`combat`] with the cards of `table`, whose decks hold [`LAND`].
pub(super) fn combat_of(
    table: GameTable,
    attacker: &str,
    blocker: Option<&str>,
    bystander: &str,
    step: TurnStep,
) -> Fight {
    let mut g = Game::with_table(table, 1);
    let lands = [g.put(g.attacker, LAND.name), g.put(g.attacker, LAND.name)];
    let attacker = g.put(g.attacker, attacker);
    let bystander = g.put(g.defender(), bystander);
    let blocker = blocker.map(|name| g.put(g.defender(), name));
    pass_until(&mut g, DecisionKind::Attacker);
    g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    if g.decide().kind == DecisionKind::Attacker {
        g.pick(DecisionKind::Attacker, Opt::Done);
    }
    pass_until(&mut g, DecisionKind::Blocker);
    if let Some(blocker) = blocker {
        g.pick(DecisionKind::Blocker, Opt::Block(blocker));
    }
    if g.decide().kind == DecisionKind::Blocker {
        g.pick(DecisionKind::Blocker, Opt::Done);
    }
    let turn = g.s.turn().number();
    stop_at_turn(&mut g, turn, step);
    Fight {
        g,
        lands,
        attacker,
        blocker,
        bystander,
    }
}

/// Passes priority, which the lands' abilities give the active player, until a decision of
/// `kind`.
fn pass_until(g: &mut Game, kind: DecisionKind) {
    while g.decide().kind == DecisionKind::Priority {
        g.pick(DecisionKind::Priority, Opt::Pass);
    }
    g.expect(kind);
}

pub(super) struct Fight {
    pub(super) g: Game,
    lands: [Slot; 2],
    pub(super) attacker: Slot,
    pub(super) blocker: Option<Slot>,
    pub(super) bystander: Slot,
}

impl Fight {
    /// Activates `ability` of an untapped land, targeting `slot`, and leaves it on the stack.
    /// The two lands are alike, so the priority decision offers one of them.
    pub(super) fn activate(&mut self, ability: u8, slot: Slot) {
        let d = self.g.expect(DecisionKind::Priority);
        let land = (options(&d).into_iter())
            .find_map(|opt| match opt {
                Opt::Activate { slot, ability: a }
                    if a == ObjectAbility::own(ability) && self.lands.contains(&slot) =>
                {
                    Some(slot)
                }
                _ => None,
            })
            .expect("an untapped land offers the ability");
        self.g.pick(
            DecisionKind::Priority,
            Opt::Activate {
                slot: land,
                ability: ObjectAbility::own(ability),
            },
        );
        if self.g.decide().kind == DecisionKind::Target {
            self.g.pick_object(DecisionKind::Target, slot);
        }
    }

    /// Passes priority until the stack is empty.
    pub(super) fn resolve_all(&mut self) {
        loop {
            self.g.expect(DecisionKind::Priority);
            if self.g.s.stack().is_empty() {
                break;
            }
            self.g.pick(DecisionKind::Priority, Opt::Pass);
        }
        self.g.s.set_profile(Profile::EXACT);
    }
}

#[test]
fn combat_roles_a_blocker_that_changes_controller_is_no_longer_a_legal_target() {
    let mut f = combat(
        OGRE.name,
        Some(SPIDER.name),
        KNIGHT.name,
        TurnStep::DeclareBlockers,
    );
    let blocker = f.blocker.unwrap();
    assert!(passes(&f.g, Filter::Blocking, blocker));
    f.activate(0, blocker);
    // In response, the attacking player gains control of the blocker, which removes it from
    // combat, so the destroy ability's only target is illegal as it resolves.
    f.activate(1, blocker);
    f.resolve_all();
    assert!(
        f.g.on_battlefield(blocker),
        "the destroy ability did nothing"
    );
    assert_eq!(f.g.s.controller(blocker), f.g.attacker);
    assert!(!passes(&f.g, Filter::Blocking, blocker));
    assert!(passes(&f.g, Filter::Blocked, f.attacker));
}

#[test]
fn combat_roles_an_attacker_whose_blocker_died_stays_blocked() {
    let mut f = combat(
        OGRE.name,
        Some(SPIDER.name),
        KNIGHT.name,
        TurnStep::DeclareBlockers,
    );
    let blocker = f.blocker.unwrap();
    f.activate(0, blocker);
    f.resolve_all();
    assert_eq!(f.g.s.object(blocker).zone(), Zone::Graveyard);
    assert!(passes(&f.g, Filter::Blocked, f.attacker));
    assert!(!passes(&f.g, Filter::Unblocked, f.attacker));
    assert!(passes(&f.g, Filter::Attacking, f.attacker));
}

#[test]
fn combat_roles_a_blocker_stays_blocking_through_both_damage_steps() {
    // The first-striking Knight attacks into a 1/4 Spider, which survives both steps.
    let mut f = combat(
        KNIGHT.name,
        Some(SPIDER.name),
        OGRE.name,
        TurnStep::FirstStrikeDamage,
    );
    let blocker = f.blocker.unwrap();
    assert!(passes(&f.g, Filter::Blocking, blocker));
    assert!(passes(&f.g, Filter::Blocked, f.attacker));
    let turn = f.g.s.turn().number();
    stop_at_turn(&mut f.g, turn, TurnStep::CombatDamage);
    assert!(f.g.on_battlefield(blocker));
    assert!(passes(&f.g, Filter::Blocking, blocker));
    assert!(passes(&f.g, Filter::Blocked, f.attacker));
}

#[test]
fn combat_roles_no_creature_is_blocking_or_blocked_after_combat() {
    let mut f = combat(
        KNIGHT.name,
        Some(SPIDER.name),
        OGRE.name,
        TurnStep::DeclareBlockers,
    );
    let blocker = f.blocker.unwrap();
    let turn = f.g.s.turn().number();
    stop_at_turn(&mut f.g, turn, TurnStep::PostcombatMain);
    for slot in [f.attacker, blocker, f.bystander] {
        for role in [Filter::Blocking, Filter::Blocked, Filter::Attacking] {
            assert!(!passes(&f.g, role, slot), "{role:?}");
        }
    }
}

#[test]
fn combat_roles_an_unblocked_attacker_is_neither_blocked_nor_blocking() {
    let f = combat(OGRE.name, None, KNIGHT.name, TurnStep::DeclareBlockers);
    assert!(passes(&f.g, Filter::Unblocked, f.attacker));
    assert!(!passes(&f.g, Filter::Blocked, f.attacker));
    // See CR 506.5: it is the only creature attacking.
    assert!(passes(&f.g, Filter::AttackingAlone, f.attacker));
    assert!(!passes(&f.g, Filter::AttackingAlone, f.bystander));
    assert!(!passes(&f.g, Filter::Blocking, f.attacker));
}

/// See CR 506.5: "A creature is attacking alone if it's attacking but no other creatures are."
#[test]
fn combat_roles_neither_of_two_attackers_is_attacking_alone() {
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut g = Game::with_table(table, 1);
    let attackers = [g.put(g.attacker, OGRE.name), g.put(g.attacker, KNIGHT.name)];
    pass_until(&mut g, DecisionKind::Attacker);
    for attacker in attackers {
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    }
    let turn = g.s.turn().number();
    stop_at_turn(&mut g, turn, TurnStep::DeclareAttackers);
    for attacker in attackers {
        assert!(passes(&g, Filter::Attacking, attacker));
        assert!(!passes(&g, Filter::AttackingAlone, attacker));
    }
}

#[test]
fn combat_roles_attacking_or_blocking_accepts_both_and_rejects_a_bystander() {
    let f = combat(
        OGRE.name,
        Some(SPIDER.name),
        KNIGHT.name,
        TurnStep::DeclareBlockers,
    );
    assert!(passes(&f.g, ATTACKING_OR_BLOCKING, f.attacker));
    assert!(passes(&f.g, ATTACKING_OR_BLOCKING, f.blocker.unwrap()));
    assert!(!passes(&f.g, ATTACKING_OR_BLOCKING, f.bystander));
}
