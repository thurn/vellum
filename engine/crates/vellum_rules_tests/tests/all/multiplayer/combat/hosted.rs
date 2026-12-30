//! "All creatures attack enchanted creature's controller each combat if able." (CR 508.1d), in a
//! game with other players to attack: whom each creature must attack, and what a cost to attack
//! that player, a ban on attacking them and a second such Aura change.

use super::*;
use crate::facade::card::Subtypes;
use crate::facade::reference::verify_all_paths;
use vellum_card::Subtype;

static ALL_ATTACK_THEM: RuleChange = RuleChange {
    players: Players::ControllerOf(Objects::AttachedTo),
    what: Governed::AttacksPlayerIfAble(permanents(Filter::Types(Types::CREATURE))),
    when: When::AsUsual,
};
pub(super) static ENEMY: CardDef = vellum_card::card(
    "Test Enemy",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[Ability::rule_change(&ALL_ATTACK_THEM)])],
);

/// P0's Aura on a new creature of `host`'s.
pub(super) fn mark(g: &mut Pod, host: Seat) -> Slot {
    let creature = g.put(host, "Test Raider");
    let aura = g.put(Seat::P0, "Test Enemy");
    let [aura, creature_ref] =
        [aura, creature].map(|slot| g.s.permanent(g.s.object_ref(slot)).unwrap());
    g.s.attach(aura, creature_ref);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    creature
}

/// A game of `seats` seats in which P0 has a bear and another creature. One creature that must
/// attack is declared without asking, so the second keeps the declaration open.
fn two_creatures(seats: usize) -> (Pod, [Slot; 2]) {
    let mut g = pod(seats);
    let creatures = ["Test Bear", "Test Raider"].map(|name| g.put(Seat::P0, name));
    (g, creatures)
}

/// The attackers P0 is offered, after the reference has checked them.
fn attackers(g: &mut Pod) -> Decision<Large> {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    d
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// The bear must attack, and of P1, P1's planeswalker and P2 it may attack only P1.
#[test]
fn a_creature_must_attack_the_enchanted_creatures_controller() {
    let (mut g, [bear, other]) = two_creatures(3);
    g.enter(Seat::P1, "Test Walker");
    mark(&mut g, Seat::P1);
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(other)]);
    g.pick(&d, Opt::attack(bear));
    g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P1));
}

/// The requirement follows the creature: once P2 controls it, they are the player to attack.
#[test]
fn the_player_to_attack_is_whoever_controls_the_creature_now() {
    let (mut g, [bear, other]) = two_creatures(3);
    let host = mark(&mut g, Seat::P1);
    g.s.board().set_controller(host, Seat::P2);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(other)]);
    g.pick(&d, Opt::attack(bear));
    g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
}

/// The enchanted creature's controller can't attack themselves, so nothing is required of their
/// creatures: they may attack anyone or nobody.
#[test]
fn the_enchanted_creatures_controller_attacks_freely() {
    let mut g = pod_from(3, Seat::P1);
    let bear = g.put(Seat::P1, "Test Bear");
    mark(&mut g, Seat::P1);
    let d = attackers(&mut g);
    assert!(options(&d).contains(&Opt::Done), "{d:?}");
    g.pick(&d, Opt::attack(bear));
    let aim = g.decide();
    let offered = options(&aim);
    assert_eq!(
        offered,
        [Opt::AttackPlayer(Seat::P2), Opt::AttackPlayer(Seat::P0)]
    );
}

/// CR 508.1d: "If a creature can't attack unless a player pays a cost, that player is not required
/// to pay that cost". Nor is a creature that can't attack P1 required to. Either may attack P2.
#[test]
fn a_cost_or_a_ban_leaves_the_creature_free() {
    for keeper in ["Test Toll", "Test Hedge"] {
        let (mut g, [bear, other]) = two_creatures(3);
        mark(&mut g, Seat::P1);
        g.put(Seat::P1, keeper);
        let d = attackers(&mut g);
        assert_eq!(
            options(&d),
            [Opt::Done, Opt::attack(bear), Opt::attack(other)],
            "{keeper}"
        );
        g.pick(&d, Opt::attack(bear));
        g.decide();
        assert_eq!(g.s.defending_player(bear), Some(Seat::P2), "{keeper}");
    }
}

/// Two of the Aura on creatures of two players make two requirements, of which attacking either
/// player obeys one.
#[test]
fn two_auras_leave_a_choice_between_their_players() {
    let (mut g, [bear, other]) = two_creatures(4);
    mark(&mut g, Seat::P1);
    mark(&mut g, Seat::P3);
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(other)]);
    g.pick(&d, Opt::attack(bear));
    let aim = g.decide();
    assert_eq!(
        options(&aim),
        [Opt::AttackPlayer(Seat::P1), Opt::AttackPlayer(Seat::P3)]
    );
}
