//! "Each defending player divides all creatures without flying they control into a "left" pile and
//! a "right" pile. Then, for each attacking creature you control, choose "left" or "right." That
//! creature can't be blocked this combat except by creatures with flying and creatures in a pile
//! with the chosen label", with one opponent and with several.

use super::*;
use crate::facade::continuous::layers;
use crate::facade::replacement::event::Sink;
use vellum_card::effect::build::{divide_left_right, label_attackers, modify, sequence, target};
use vellum_card::phrases::{blocked_by, creature_you_control};
use vellum_card::{BlockedBy, Declared, Keywords, Modification, PileSide, Purpose};
use vellum_kernel::ids::SlotId as _;

const FLYING: Filter = Filter::Keywords(Keywords::FLYING);
const CREATURE: Filter = Filter::Types(Types::CREATURE);

pub(super) static RIVER: CardDef = vellum_card::card(
    "Test River",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::attack_with(
            Players::You,
            CREATURE,
            Declared::ANY,
        ))
        .effect(&sequence(&[
            divide_left_right(Filter::All(&[CREATURE, Filter::Not(&FLYING)])),
            label_attackers(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[creature_you_control(), Filter::Attacking]),
            }),
            change_rule(
                &blocked_by(Objects::Those, BlockedBy::OnlyMatchingOrInPile(&FLYING)),
                Duration::EndOfCombat,
            ),
        ]))])],
);

pub(super) static KITE: CardDef = vellum_card::card(
    "Test Kite",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::FLYING)],
);

/// "{0}: Target creature gains flying until end of turn."
static LIFT: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ));
/// "{0}: Target creature loses flying until end of turn."
static GROUND: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&modify(
        target(),
        &[Modification::LoseKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ));

pub(super) static LIFTER: CardDef = vellum_card::card(
    "Test Lifter",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[LIFT])],
);
pub(super) static GROUNDER: CardDef = vellum_card::card(
    "Test Grounder",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[GROUND])],
);

const RIVER_DECK: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Bear"),
    (2, "Test River"),
    (2, "Test Kite"),
    (1, "Test Lifter"),
    (1, "Test Grounder"),
    (1, "Test Banner"),
];

const LEFT: Opt<Large> = Opt::Number(0);
const RIGHT: Opt<Large> = Opt::Number(1);
const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const P2: Seat = Seat::P2;

fn river(seats: usize) -> Pod {
    let mut g = pod_with(RIVER_DECK, seats, P0);
    g.put(P0, "Test River");
    g
}

impl Pod {
    fn bears<const N: usize>(&mut self, owner: Seat) -> [Slot; N] {
        [(); N].map(|()| self.put(owner, "Test Bear"))
    }

    /// `count` tokens of `owner`'s that share a slot.
    fn stack(&mut self, owner: Seat, count: u32) -> Slot {
        let tokens = (Slot::pool())
            .find(|&slot| self.s.object(slot).zone() == Zone::Nowhere)
            .unwrap();
        let human =
            vellum_kernel::query::Copiable::of_card(self.t.index_named("Test Human").unwrap());
        (self
            .s
            .make_token_stack(&self.t, tokens, owner, human, count.into()))
        .unwrap();
        self.s.board().place(tokens, Zone::Battlefield).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        tokens
    }

    /// `player` is asked to divide `grounded` creatures, and puts `pile` into the left pile.
    fn divide(&mut self, player: Seat, grounded: u16, pile: &[Slot]) {
        let d = self.pass_to_question();
        assert_eq!(
            (d.player, d.prompt.purpose, d.prompt.count),
            (player, Purpose::SeparateRevealed, grounded)
        );
        assert!(d.prompt.labels_piles());
        for (picked, &slot) in pile.iter().enumerate() {
            let d = self.decide();
            self.pick(&d, Opt::Object(slot));
            if picked + 1 == usize::from(grounded) {
                // Nothing is left to pick.
                return;
            }
        }
        let d = self.decide();
        self.pick(&d, Opt::Done);
    }

    /// Passes priority until the resolving ability asks a question.
    fn pass_to_question(&mut self) -> Decision<Large> {
        loop {
            let d = self.decide();
            if d.kind != DecisionKind::Priority {
                return d;
            }
            self.pick(&d, Opt::Pass);
        }
    }

    /// The active player is asked for the label of `attacker`, and chooses `side`.
    fn label(&mut self, attacker: Slot, side: Opt<Large>) {
        let d = self.pass_to_question();
        assert_eq!(
            (d.player, d.prompt.purpose),
            (P0, Purpose::ChooseRevealedPile)
        );
        let slot = u16::try_from(attacker.index()).unwrap();
        assert_eq!(d.prompt.labelled_attacker(), Some(slot));
        self.pick(&d, side);
    }

    fn can_block(&mut self, blocker: Slot, attacker: Slot) -> bool {
        layers::refresh(&mut self.s, &self.t, &mut Sink::off()).unwrap();
        crate::facade::combat::can_block(&self.s, &self.t, blocker, attacker)
    }
}

#[test]
fn only_the_chosen_pile_and_flyers_block_each_attacker() {
    let mut g = river(3);
    let attackers: [Slot; 2] = g.bears(P0);
    let [one, two] = g.bears(P1);
    let kite = g.put(P1, "Test Kite");
    g.attack(&attackers.map(|slot| (slot, P1)));
    g.divide(P1, 2, &[one]);
    g.label(attackers[0], LEFT);
    g.label(attackers[1], RIGHT);
    let d = g.pass_to_question();
    assert_eq!((d.kind, d.player), (DecisionKind::Blocker, P1));
    let [first, second] = attackers;
    assert_eq!(
        [one, two, kite].map(|b| g.can_block(b, first)),
        [true, false, true]
    );
    assert_eq!(
        [one, two, kite].map(|b| g.can_block(b, second)),
        [false, true, true]
    );
    assert_eq!(g.s.piles_of(one), [PileSide::Left]);
    assert_eq!(g.s.piles_of(kite), []);
    assert_eq!(g.s.attack_labels(second), [PileSide::Right]);
}

/// Each defending player divides their own creatures, in turn order, one with none is asked
/// nothing, and an attacker's label is about the piles of the player it attacks.
#[test]
fn each_defending_player_divides_their_own_creatures() {
    let mut g = river(4);
    let [at_one, at_two, at_three] = g.bears(P0);
    let [mine] = g.bears(P1);
    let [theirs, other] = g.bears(P2);
    g.put(Seat::P3, "Test Kite");
    g.attack(&[(at_one, P1), (at_two, P2), (at_three, Seat::P3)]);
    g.divide(P1, 1, &[mine]);
    g.divide(P2, 2, &[theirs]);
    g.label(at_one, RIGHT);
    g.label(at_two, LEFT);
    // P3's piles are empty, but an effect could make the third attacker attack another player.
    g.label(at_three, RIGHT);
    let d = g.pass_to_question();
    assert_eq!(d.kind, DecisionKind::Blocker, "{d:?}");
    assert!(!g.can_block(mine, at_one));
    assert!(g.can_block(theirs, at_two));
    assert!(!g.can_block(other, at_two));
    assert_eq!(g.s.attack_labels(at_three), [PileSide::Right]);
}

/// The first ruling is about an attacker that arrives later, and the second about a blocker that
/// does: the attacker has no label, and the blocker is in no pile.
#[test]
fn creatures_that_arrive_after_the_division() {
    let mut g = river(3);
    let [attacker] = g.bears(P0);
    let [blocker] = g.bears(P1);
    g.attack(&[(attacker, P1)]);
    g.divide(P1, 1, &[]);
    g.label(attacker, RIGHT);
    let [late] = g.bears(P1);
    assert!(g.can_block(blocker, attacker));
    assert!(!g.can_block(late, attacker));
    let [joins] = g.bears(P0);
    let permanent = g.s.permanent_at(joins).unwrap();
    g.s.declare_attacker(permanent, P1);
    assert!(g.can_block(blocker, joins));
    assert!(g.can_block(late, joins));
}

/// With no creature to divide nobody is asked anything, and what arrives later can't block.
#[test]
fn a_defender_with_no_creature_is_asked_nothing() {
    let mut g = river(3);
    let [attacker] = g.bears(P0);
    let kite = g.put(P1, "Test Kite");
    g.attack(&[(attacker, P1)]);
    let d = g.pass_to_question();
    assert_eq!(d.kind, DecisionKind::Blocker, "{d:?}");
    let [late] = g.bears(P1);
    assert!(g.can_block(kite, attacker));
    assert!(!g.can_block(late, attacker));
}

/// An attacker whose planeswalker has left still attacks and can be blocked (see CR 506.4c), so it
/// needs a label.
#[test]
fn an_attacker_whose_planeswalker_left_is_labelled() {
    let mut g = river(2);
    let [attacker] = g.bears(P0);
    let [one, _] = g.bears(P1);
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(attacker));
    g.decide();
    let permanent = g.s.permanent_at(attacker).unwrap();
    g.s.choose_attacked(permanent, AttackTarget::RemovedPlaneswalker(P1));
    assert_eq!(g.s.defending_player(attacker), None);
    g.divide(P1, 2, &[one]);
    g.label(attacker, LEFT);
    assert_eq!(g.s.attack_labels(attacker), [PileSide::Left]);
}

#[test]
fn a_creature_that_changes_controller_is_in_no_pile() {
    let mut g = river(3);
    let [attacker] = g.bears(P0);
    let [blocker] = g.bears(P2);
    g.attack(&[(attacker, P1)]);
    g.divide(P2, 1, &[]);
    g.label(attacker, RIGHT);
    assert_eq!(g.s.piles_of(blocker), [PileSide::Right]);
    g.s.board().set_controller(blocker, P1);
    assert!(!g.can_block(blocker, attacker));
    assert_eq!(g.s.piles_of(blocker), []);
    g.s.board().set_controller(blocker, P2);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert_eq!(g.s.piles_of(blocker), [PileSide::Right], "the same object");
}

#[test]
fn gained_flying_blocks_anything_and_lost_flying_nothing() {
    let mut g = river(3);
    let [attacker] = g.bears(P0);
    let [bear] = g.bears(P1);
    let kite = g.put(P1, "Test Kite");
    let lifter = g.put(P0, "Test Lifter");
    let grounder = g.put(P0, "Test Grounder");
    g.attack(&[(attacker, P1)]);
    g.divide(P1, 1, &[bear]);
    g.label(attacker, RIGHT);
    assert_eq!(
        [bear, kite].map(|b| g.can_block(b, attacker)),
        [false, true]
    );
    g.resolve(lifter, &LIFT, Some(bear));
    g.resolve(grounder, &GROUND, Some(kite));
    assert_eq!(
        [bear, kite].map(|b| g.can_block(b, attacker)),
        [true, false]
    );
}

/// Each ability has piles of its own, and an attacker obeys both labels.
#[test]
fn two_abilities_keep_separate_piles() {
    let mut g = river(3);
    g.put(P0, "Test River");
    let [attacker] = g.bears(P0);
    let [one, two, three] = g.bears(P1);
    g.attack(&[(attacker, P1)]);
    let order = g.pass_to_question();
    if order.prompt.purpose != Purpose::SeparateRevealed {
        g.pick(&order, order.candidates.option(Choice(0)).unwrap());
    }
    g.divide(P1, 3, &[one, two]);
    g.label(attacker, LEFT);
    g.divide(P1, 3, &[one, three]);
    g.label(attacker, RIGHT);
    assert_eq!(
        [one, two, three].map(|b| g.can_block(b, attacker)),
        [false, true, false]
    );
    assert_eq!(g.s.piles_of(two), [PileSide::Left, PileSide::Right]);
    assert_eq!(
        g.s.attack_labels(attacker),
        [PileSide::Left, PileSide::Right]
    );
}

#[test]
fn the_labels_end_with_the_combat() {
    let mut g = river(3);
    let [attacker] = g.bears(P0);
    let [blocker] = g.bears(P1);
    g.attack(&[(attacker, P1)]);
    g.divide(P1, 1, &[blocker]);
    g.label(attacker, RIGHT);
    while g.s.turn().step() != TurnStep::PostcombatMain {
        let d = g.decide();
        let opt = if d.kind == DecisionKind::Priority {
            Opt::Pass
        } else {
            Opt::Done
        };
        g.pick(&d, opt);
    }
    assert_eq!(g.s.piles_of(blocker), []);
    assert_eq!(g.s.attack_labels(attacker), []);
}

/// Tokens that are alike share a slot until one of them is told apart from the others.
#[test]
fn each_token_of_a_stack_is_divided_and_labelled_by_itself() {
    let mut g = river(3);
    g.stack(P0, 2);
    let blockers = g.stack(P1, 3);
    let mut d = g.pass_to_question();
    // Both tokens attack P1.
    while matches!(d.kind, DecisionKind::Attacker | DecisionKind::AttackTarget) {
        let opt = (d.candidates.options())
            .find(|&opt| opt != Opt::Done && opt != Opt::AttackPlayer(P2))
            .unwrap_or(Opt::Done);
        g.pick(&d, opt);
        d = g.pass_to_question();
    }
    assert_eq!(
        (d.player, d.prompt.purpose),
        (P1, Purpose::SeparateRevealed)
    );
    g.pick(&d, Opt::Object(blockers));
    let d = g.decide();
    g.pick(&d, Opt::Done);
    for side in [LEFT, RIGHT] {
        let d = g.decide();
        assert_eq!(d.prompt.purpose, Purpose::ChooseRevealedPile);
        g.pick(&d, side);
    }
    let humans: Vec<Slot> = (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.definition_name(&g.t, slot) == "Test Human")
        .collect();
    let of = |labels: &dyn Fn(Slot) -> Vec<PileSide>, side| -> u64 {
        (humans.iter())
            .filter(|&&slot| labels(slot) == [side])
            .map(|&slot| g.s.multiplicity(slot))
            .sum()
    };
    for (side, pile) in [(PileSide::Left, 1), (PileSide::Right, 2)] {
        assert_eq!(of(&|slot| g.s.piles_of(slot), side), pile, "{side:?}");
        assert_eq!(of(&|slot| g.s.attack_labels(slot), side), 1, "{side:?}");
    }
}
