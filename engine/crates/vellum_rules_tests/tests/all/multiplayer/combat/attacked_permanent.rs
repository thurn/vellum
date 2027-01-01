//! "Target creature attacks this planeswalker during its controller's next turn if able." (see CR
//! 508.1d), in a game with other players to attack: when the requirement applies, to whom, and what
//! a ban, a cost, another requirement and a band change. The attack picks are checked against the
//! enumerating reference on every path in each game here.

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::TurnPhase;
use vellum_card::effect::build::{target, this};

static ATTACKS_THIS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttacksPermanentIfAble(target(), this()),
    when: When::AsUsual,
};
static NEXT_TURN: Effect = change_rule(&ATTACKS_THIS, Duration::DuringTheirNextTurn);
static THIS_TURN: Effect = change_rule(&ATTACKS_THIS, Duration::EndOfTurn);
/// "{0}: Target creature attacks this planeswalker during its controller's next turn if able."
static LURES_NEXT_TURN: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&NEXT_TURN);
/// "{0}: Target creature attacks this planeswalker this turn if able."
static LURES_NOW: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&THIS_TURN);

pub(super) static LURE: CardDef = CardDef {
    name: "Test Lure",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        abilities: &[LURES_NEXT_TURN, LURES_NOW],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static NO_COMBATS: RuleChange = RuleChange {
    players: Players::Target(SpecIx::new(0)),
    what: Governed::TakePhase(TurnPhase::Combat),
    when: When::Never,
};
static ANY_PLAYER: [TargetSpec; 1] = [TargetSpec::player()];
static SKIPS_COMBATS: Effect = change_rule(&NO_COMBATS, Duration::DuringTheirNextTurn);
/// "{0}: Target player skips all combat phases of their next turn."
static CALLS_TRUCE: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_PLAYER)
    .effect(&SKIPS_COMBATS);
pub(super) static TRUCE: CardDef = vellum_card::card(
    "Test Truce",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[CALLS_TRUCE])],
);

const TRUCE_DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (1, "Test Lure"),
    (1, "Test Truce"),
];

/// A game of three in which P0, the active player, has a bear and another creature, and P1 has a
/// Lure that the bear must attack this turn.
fn lured() -> (Pod, [Slot; 2], Slot) {
    let mut g = pod(3);
    let creatures = ["Test Bear", "Test Raider"].map(|name| g.put(Seat::P0, name));
    let lure = g.enter(Seat::P1, "Test Lure");
    g.resolve(lure, &LURES_NOW, Some(creatures[0]));
    (g, creatures, lure)
}

/// The attackers the active player is offered, after the reference has checked them.
fn attackers(g: &mut Pod) -> Decision<Large> {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    d
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

fn attacks_lure(g: &Pod, creature: Slot, lure: Slot) -> bool {
    g.s.object(creature).attack_target() == Some(AttackTarget::Planeswalker(lure))
}

/// Of P1, P2 and two planeswalkers, the bear may attack only the one that says so. The other
/// creature is free.
#[test]
fn a_creature_must_attack_that_planeswalker_and_no_other_defender() {
    let (mut g, [bear, other], lure) = lured();
    g.enter(Seat::P2, "Test Walker");
    let d = attackers(&mut g);
    assert_attack_choices(&d, &[Opt::attack(bear), Opt::attack(other)]);
    g.pick(&d, Opt::attack(bear));
    let d = g.decide();
    assert!(attacks_lure(&g, bear, lure));
    assert_eq!(options(&d), [Opt::Done, Opt::attack(other)]);
}

/// The next turn is that of whoever controls the creature as it begins, and the turns between ask
/// nothing of it.
#[test]
fn the_requirement_waits_for_the_creatures_controllers_next_turn() {
    for controller in [Seat::P0, Seat::P2] {
        let mut g = pod_from(3, Seat::P1);
        let bear = g.put(Seat::P0, "Test Bear");
        let others = [Seat::P0, Seat::P2].map(|seat| g.put(seat, "Test Raider"));
        let lure = g.enter(Seat::P1, "Test Lure");
        g.resolve(lure, &LURES_NEXT_TURN, Some(bear));
        g.s.board().set_controller(bear, controller);
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        let mut d = attackers(&mut g);
        if controller == Seat::P0 {
            // P2's turn comes first.
            assert_eq!(options(&d), [Opt::Done, Opt::attack(others[1])]);
            g.pick(&d, Opt::Done);
            d = attackers(&mut g);
        }
        assert_eq!(g.s.turn().active(), controller);
        assert!(!options(&d).contains(&Opt::Done), "{d:?}");
        g.pick(&d, Opt::attack(bear));
        let d = g.decide();
        assert!(attacks_lure(&g, bear, lure));
        g.pick(&d, Opt::Done);
        // The controller's turn after that one asks nothing.
        loop {
            let d = attackers(&mut g);
            let again = g.s.turn().active() == controller;
            assert!(options(&d).contains(&Opt::Done), "{d:?}");
            if again {
                break;
            }
            g.pick(&d, Opt::Done);
        }
    }
}

/// Passes priority until `active` has it in `step` of their turn.
fn pass_to(g: &mut Pod, active: Seat, step: TurnStep) {
    loop {
        let d = g.decide();
        if (g.s.turn().active(), g.s.turn().step()) == (active, step) {
            return;
        }
        let pass = if d.kind == DecisionKind::Attacker {
            Opt::Done
        } else {
            Opt::Pass
        };
        g.pick(&d, pass);
    }
}

/// `seat` gains lasting control of `creature`.
fn steal(g: &mut Pod, seat: Seat, creature: Slot) {
    g.s.board().set_controller(creature, seat);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
}

/// Passes to the attack of `active`'s turn and says whether `bear` must attack `lure` in it.
/// `active` needs another creature, because an attack with only one option is not asked about.
fn must_attack(g: &mut Pod, active: Seat, bear: Slot, lure: Slot) -> bool {
    pass_to(g, active, TurnStep::BeginningOfCombat);
    let d = attackers(g);
    assert_eq!(g.s.turn().active(), active);
    assert!(options(&d).contains(&Opt::attack(bear)), "{d:?}");
    if options(&d).contains(&Opt::Done) {
        g.pick(&d, Opt::Done);
        return false;
    }
    g.pick(&d, Opt::attack(bear));
    let d = g.decide();
    assert!(attacks_lure(g, bear, lure));
    g.pick(&d, Opt::Done);
    true
}

/// A creature that another player takes in its controller's turn before attackers are declared
/// has had no chance to attack, so the requirement waits for its new controller's next turn, and
/// ends with that one.
#[test]
fn a_creature_stolen_before_it_could_attack_must_attack_on_its_new_controllers_turn() {
    for step in [TurnStep::Upkeep, TurnStep::BeginningOfCombat] {
        let mut g = pod_from(3, Seat::P1);
        let bear = g.put(Seat::P0, "Test Bear");
        let [raider, _] = [Seat::P0, Seat::P2].map(|seat| g.put(seat, "Test Raider"));
        let lure = g.enter(Seat::P1, "Test Lure");
        g.resolve(lure, &LURES_NEXT_TURN, Some(bear));
        // P2's turn comes first, then P0's.
        pass_to(&mut g, Seat::P0, step);
        steal(&mut g, Seat::P2, bear);
        let d = attackers(&mut g);
        assert_eq!(g.s.turn().active(), Seat::P0);
        assert_eq!(options(&d), [Opt::Done, Opt::attack(raider)]);
        g.pick(&d, Opt::Done);
        assert!(must_attack(&mut g, Seat::P2, bear, lure));
        pass_to(&mut g, Seat::P0, TurnStep::Upkeep);
        assert!(!must_attack(&mut g, Seat::P2, bear, lure));
    }
}

/// A creature taken after it attacked owes nothing more, and neither does one that had to attack
/// "this turn", whenever it was taken.
#[test]
fn a_creature_stolen_after_its_attack_or_from_this_turns_requirement_owes_nothing() {
    let mut g = pod_from(3, Seat::P1);
    let bear = g.put(Seat::P0, "Test Bear");
    for seat in [Seat::P0, Seat::P2] {
        g.put(seat, "Test Raider");
    }
    let lure = g.enter(Seat::P1, "Test Lure");
    g.resolve(lure, &LURES_NEXT_TURN, Some(bear));
    assert!(must_attack(&mut g, Seat::P0, bear, lure));
    pass_to(&mut g, Seat::P0, TurnStep::PostcombatMain);
    steal(&mut g, Seat::P2, bear);
    assert!(!must_attack(&mut g, Seat::P2, bear, lure));

    let (mut g, [bear, _], lure) = lured();
    steal(&mut g, Seat::P2, bear);
    assert!(!must_attack(&mut g, Seat::P2, bear, lure));
}

/// In a turn whose combat phases are skipped, the requirement ends with the turn, unless another
/// player took the creature during it.
#[test]
fn a_turn_without_combat_ends_the_requirement_unless_the_creature_was_stolen() {
    for stolen in [false, true] {
        let mut g = pod_with(TRUCE_DECK, 3, Seat::P1);
        let bear = g.put(Seat::P0, "Test Bear");
        let lure = g.enter(Seat::P1, "Test Lure");
        for seat in [Seat::P0, Seat::P2] {
            g.put(seat, "Test Raider");
        }
        let truce = g.put(Seat::P1, "Test Truce");
        g.resolve(lure, &LURES_NEXT_TURN, Some(bear));
        let player = Target::player(SpecIx::new(0), Seat::P0);
        g.resolve_at(truce, &CALLS_TRUCE, player);
        pass_to(&mut g, Seat::P0, TurnStep::Upkeep);
        let holder = if stolen { Seat::P2 } else { Seat::P0 };
        steal(&mut g, holder, bear);
        // No attack comes before P0's turn is over.
        pass_to(&mut g, Seat::P0, TurnStep::PostcombatMain);
        pass_to(&mut g, Seat::P1, TurnStep::Upkeep);
        assert_eq!(must_attack(&mut g, holder, bear, lure), stolen);
    }
}

/// A ban on attacking P1 or their planeswalkers leaves the bear free. A cost to attack P1 alone
/// does not, since attacking the planeswalker costs nothing.
#[test]
fn a_ban_frees_the_creature_and_a_cost_to_attack_the_player_does_not() {
    let (mut g, [bear, other], _) = lured();
    g.put(Seat::P1, "Test Hedge");
    let d = attackers(&mut g);
    assert_attack_choices(&d, &[Opt::Done, Opt::attack(bear), Opt::attack(other)]);

    let (mut g, [bear, other], lure) = lured();
    g.put(Seat::P1, "Test Toll");
    let d = attackers(&mut g);
    assert_attack_choices(&d, &[Opt::attack(bear), Opt::attack(other)]);
    g.pick(&d, Opt::attack(bear));
    g.decide();
    assert!(attacks_lure(&g, bear, lure));
}

/// A planeswalker that left and came back is another object, which nothing must attack
/// (see CR 400.7).
#[test]
fn a_planeswalker_that_returned_is_not_the_one_to_attack() {
    let (mut g, [bear, other], lure) = lured();
    g.s.board().place(lure, Zone::Exile).unwrap();
    g.s.board().place(lure, Zone::Battlefield).unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let d = attackers(&mut g);
    assert_attack_choices(&d, &[Opt::Done, Opt::attack(bear), Opt::attack(other)]);
}

/// A creature can obey one of two requirements that name different things to attack, and chooses
/// which. Two for the same planeswalker outnumber one for a player.
#[test]
fn requirements_to_attack_different_defenders_leave_the_best_of_them() {
    let (mut g, [bear, _], lure) = lured();
    super::hosted::mark(&mut g, Seat::P2);
    let d = attackers(&mut g);
    g.pick(&d, Opt::attack(bear));
    let aim = g.decide();
    assert_eq!(
        options(&aim),
        [Opt::AttackPlayer(Seat::P2), Opt::Defender(Some(lure))]
    );

    let (mut g, [bear, _], lure) = lured();
    super::hosted::mark(&mut g, Seat::P2);
    g.resolve(lure, &LURES_NOW, Some(bear));
    let d = attackers(&mut g);
    g.pick(&d, Opt::attack(bear));
    g.decide();
    assert!(attacks_lure(&g, bear, lure));
}

/// A band attacks one thing together (see CR 702.22d), so a creature that must attack the
/// planeswalker can join a band that attacks it, and none that attacks a player.
#[test]
fn a_creature_that_must_attack_elsewhere_joins_no_band() {
    for (at_lure, joins) in [(false, false), (true, true)] {
        let (mut g, [bear, _], lure) = lured();
        let bander = g.put(Seat::P0, "Test Bander");
        let band = |slot| Opt::Attack {
            slot,
            band: Some(bander),
        };
        let d = attackers(&mut g);
        g.pick(&d, band(bander));
        let aim = g.decide();
        g.pick(
            &aim,
            if at_lure {
                Opt::Defender(Some(lure))
            } else {
                Opt::AttackPlayer(Seat::P2)
            },
        );
        let offered = options(&g.decide());
        assert!(offered.contains(&Opt::attack(bear)), "{offered:?}");
        assert_eq!(offered.contains(&band(bear)), joins, "{offered:?}");
    }
}
