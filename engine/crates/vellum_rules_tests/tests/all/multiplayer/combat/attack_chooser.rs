//! A player who chooses which creatures of the active player attack (`Governed::ChooseAttackers`):
//! what each attacks, and whether to pay what the attack costs, stay the active player's to choose.
//! P0 is the active player in every game.

use super::*;
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{Pending, Tracker};
use vellum_card::CostPart;

/// "You choose which creatures attack this turn."
static YOU_CHOOSE: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::ChooseAttackers(Players::You),
    when: When::AsUsual,
};
static COMMANDS: Effect = change_rule(&YOU_CHOOSE, Duration::EndOfTurn);
static COMMAND: Ability = Ability::activated(Cost::NONE).effect(&COMMANDS);
pub(super) static WARLORD: CardDef = vellum_card::card(
    "Test Warlord",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[COMMAND])],
);

/// "This creature can't attack unless you return an enchantment you control to its owner's hand."
static BY_RETURNING: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCostPart {
        creatures: Objects::This,
        cost: &const { CostPart::return_to_hand(Filter::Types(Types::ENCHANTMENT)) },
    },
    when: When::AsUsual,
};
pub(super) static PAYER: CardDef = vellum_card::card(
    "Test Payer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&BY_RETURNING)])
        .power_toughness(2, 2)],
);
/// "{0}: Untap all creatures that attacked this turn.", which has the turn remember them.
static UNTAP_ATTACKERS: Effect = Effect::Untap(permanents(Filter::AttackedThisTurn));
pub(super) static RELIC: CardDef = vellum_card::card(
    "Test Relic",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&UNTAP_ATTACKERS)])],
);

fn who(d: &Decision<Large>) -> (DecisionKind, Seat, Seat) {
    (d.kind, d.player, d.decider)
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// `d` offers to attack with nothing more and with each of `creatures`, whichever came first.
fn offers_only(d: &Decision<Large>, creatures: &[Slot]) -> bool {
    let options = options(d);
    options.len() == creatures.len() + 1
        && options.contains(&Opt::Done)
        && (creatures.iter()).all(|&slot| options.contains(&Opt::attack(slot)))
}

/// `creature`, chosen by P1, attacks P2.
fn declare(g: &mut Pod, creature: Slot) {
    let d = g.pass_until(DecisionKind::Attacker);
    assert_eq!(who(&d), (DecisionKind::Attacker, Seat::P0, Seat::P1));
    g.pick(&d, Opt::attack(creature));
    let aim = g.decide();
    assert_eq!(who(&aim), (DecisionKind::AttackTarget, Seat::P0, Seat::P0));
    g.pick(&aim, Opt::AttackPlayer(Seat::P2));
}

fn attacked_this_turn(g: &Pod, slot: Slot) -> bool {
    g.s.tracked(Tracker::AttackedThisTurn, slot)
}

/// The other player picks the creatures and may pick none, and the active player says what each of
/// them attacks.
#[test]
fn another_player_chooses_which_creatures_attack() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let warlord = g.put(Seat::P1, "Test Warlord");
    let bear = g.put(Seat::P0, "Test Bear");
    let raider = g.put(Seat::P0, "Test Raider");
    g.resolve(warlord, &COMMAND, None);
    let d = g.pass_until(DecisionKind::Attacker);
    assert!(offers_only(&d, &[bear, raider]));
    verify_all_paths(&g.s, &g.t);
    declare(&mut g, bear);
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::Done);
    g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    assert!(attacked_this_turn(&g, bear) && !attacked_this_turn(&g, raider));
}

/// Of two players who each choose, the one whose effect began last does (CR 613.7).
#[test]
fn the_last_player_to_say_so_chooses() {
    for (order, chooser) in [
        ([Seat::P1, Seat::P2], Seat::P2),
        ([Seat::P2, Seat::P1], Seat::P1),
    ] {
        let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
        g.put(Seat::P0, "Test Bear");
        let warlords = [Seat::P1, Seat::P2].map(|owner| (owner, g.put(owner, "Test Warlord")));
        for player in order {
            let &(_, warlord) = warlords.iter().find(|&&(o, _)| o == player).unwrap();
            g.resolve(warlord, &COMMAND, None);
        }
        let d = g.pass_until(DecisionKind::Attacker);
        assert_eq!(who(&d), (DecisionKind::Attacker, Seat::P0, chooser));
    }
}

/// The active player chooses again once the chooser has left the game, and the attack so far stands.
#[test]
fn the_active_player_chooses_once_the_chooser_has_left() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let warlord = g.put(Seat::P1, "Test Warlord");
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    g.resolve(warlord, &COMMAND, None);
    declare(&mut g, bear);
    g.pass_until(DecisionKind::Attacker);
    crate::facade::concede(&mut g.s, &g.t, &mut g.x, Seat::P1);
    let d = g.pass_until(DecisionKind::Attacker);
    assert_eq!(who(&d), (DecisionKind::Attacker, Seat::P0, Seat::P0));
}

/// A board on which each creature attacks a player of `taxed` only for {2}, and P0 has four lands.
fn at_a_cost(taxed: &[Seat]) -> (Pod, [Slot; 2]) {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let warlord = g.put(Seat::P1, "Test Warlord");
    let creatures = ["Test Bear", "Test Raider"].map(|name| g.put(Seat::P0, name));
    for &player in taxed {
        g.put(player, "Test Toll");
    }
    for _ in 0..4 {
        g.put(Seat::P0, "Test Land");
    }
    g.resolve(warlord, &COMMAND, None);
    (g, creatures)
}

/// Both creatures are chosen, and P0 is asked to pay {4} before either taps.
fn asked_for_both(g: &mut Pod, [bear, raider]: [Slot; 2]) -> Decision<Large> {
    declare(g, bear);
    declare(g, raider);
    let d = g.decide();
    assert_eq!(who(&d), (DecisionKind::YesNo, Seat::P0, Seat::P0));
    assert_eq!(d.prompt.cost, vellum_card::ManaCost::generic(4));
    assert!(!g.s.object(bear).is_tapped() && !g.s.object(raider).is_tapped());
    d
}

/// CR 508.1d: a cost to attack need not be paid. The attack is taken back, nothing of it is
/// remembered, and P1 proposes an attack that costs less each time, until no such attack is left.
#[test]
fn the_active_player_may_refuse_to_pay_for_the_attack_chosen() {
    let (mut g, creatures) = at_a_cost(&[Seat::P1, Seat::P2]);
    let [bear, raider] = creatures;
    let d = asked_for_both(&mut g, creatures);
    g.pick(&d, Opt::No);
    assert!(!g.s.object(bear).is_attacking() && !g.s.object(raider).is_attacking());
    assert!(!attacked_this_turn(&g, bear) && !attacked_this_turn(&g, raider));
    declare(&mut g, raider);
    let mut d = g.decide();
    if d.kind == DecisionKind::Attacker {
        assert_eq!(options(&d), [Opt::Done], "one creature's cost at most");
        g.pick(&d, Opt::Done);
        d = g.decide();
    }
    assert_eq!(who(&d), (DecisionKind::YesNo, Seat::P0, Seat::P0));
    g.pick(&d, Opt::No);
    let d = g.decide();
    assert_ne!(d.kind, DecisionKind::Attacker, "nothing is left to propose");
    assert!(!attacked_this_turn(&g, raider));
}

/// The active player can't refuse an attack that costs nothing by aiming it where it costs
/// something: a creature chosen again attacks a player who is free to attack.
#[test]
fn a_refused_cost_leaves_the_attacks_that_are_free() {
    let (mut g, [bear, raider]) = at_a_cost(&[Seat::P2]);
    declare(&mut g, bear);
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::Done);
    let d = g.decide();
    assert_eq!(who(&d), (DecisionKind::YesNo, Seat::P0, Seat::P0));
    g.pick(&d, Opt::No);
    let d = g.decide();
    assert!(offers_only(&d, &[bear, raider]));
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(bear));
    let d = g.decide();
    assert_eq!(
        d.kind,
        DecisionKind::Attacker,
        "one player is left to aim at"
    );
    g.pick(&d, Opt::Done);
    let d = g.decide();
    assert_ne!(d.kind, DecisionKind::YesNo);
    assert_eq!(g.s.defending_player(bear), Some(Seat::P1));
    assert!(attacked_this_turn(&g, bear));
}

/// With a yes the attack stands, taps its creatures and is remembered.
#[test]
fn the_active_player_may_pay_for_the_attack_chosen() {
    let (mut g, creatures) = at_a_cost(&[Seat::P1, Seat::P2]);
    let d = asked_for_both(&mut g, creatures);
    g.pick(&d, Opt::Yes);
    g.decide();
    for creature in creatures {
        assert!(g.s.object(creature).is_attacking() && g.s.object(creature).is_tapped());
        assert!(attacked_this_turn(&g, creature));
    }
}

/// A cost that is not mana is asked about too, and only the creature that owes it is out of the next
/// attack.
#[test]
fn the_active_player_may_refuse_a_cost_that_is_not_mana() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let warlord = g.put(Seat::P1, "Test Warlord");
    let relic = g.put(Seat::P0, "Test Relic");
    let payer = g.put(Seat::P0, "Test Payer");
    let bear = g.put(Seat::P0, "Test Bear");
    g.resolve(warlord, &COMMAND, None);
    declare(&mut g, payer);
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::Done);
    let d = g.decide();
    assert_eq!(who(&d), (DecisionKind::YesNo, Seat::P0, Seat::P0));
    g.pick(&d, Opt::No);
    let d = g.decide();
    assert_eq!(options(&d), [Opt::Done, Opt::attack(bear)]);
    assert!(!g.s.object(payer).is_attacking());
    assert!(g.s.battlefield().contains(&relic));
}

/// While P0 is asked to pay, the player they attack, the one who chose, or P0 may leave the game.
#[test]
fn a_player_leaves_while_the_payment_is_agreed_to() {
    for leaver in [Seat::P0, Seat::P1, Seat::P2] {
        let (mut g, creatures) = at_a_cost(&[Seat::P1, Seat::P2]);
        asked_for_both(&mut g, creatures);
        assert!(matches!(g.s.pending(), Pending::AgreeToAttack { .. }));
        crate::facade::concede(&mut g.s, &g.t, &mut g.x, leaver);
        if leaver == Seat::P2 {
            // Two players are left, so the game goes on with one player to attack.
            assert!(!matches!(g.s.pending(), Pending::AgreeToAttack { .. }));
        }
        let d = g.decide();
        assert_ne!(d.decider, leaver);
    }
}

fn in_band(slot: Slot, first: Slot) -> Opt<Large> {
    Opt::Attack {
        slot,
        band: Some(first),
    }
}

/// P1 chooses `creature`, and what P0 is then asked about it.
fn chosen(g: &mut Pod, creature: Slot) -> Decision<Large> {
    let d = g.pass_until(DecisionKind::Attacker);
    assert_eq!(who(&d), (DecisionKind::Attacker, Seat::P0, Seat::P1));
    g.pick(&d, Opt::attack(creature));
    let aim = g.decide();
    assert_eq!(who(&aim), (DecisionKind::AttackTarget, Seat::P0, Seat::P0));
    aim
}

const PLAYERS: [Opt<Large>; 2] = [Opt::AttackPlayer(Seat::P1), Opt::AttackPlayer(Seat::P2)];

/// CR 702.22c: P1 chooses only the creatures, and P0, who declares them, says which are in a band.
/// The bear joins the band and attacks what it does (CR 702.22d), with no question.
#[test]
fn the_active_player_declares_the_bands() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let warlord = g.put(Seat::P1, "Test Warlord");
    let bander = g.put(Seat::P0, "Test Bander");
    let bear = g.put(Seat::P0, "Test Bear");
    let raider = g.put(Seat::P0, "Test Raider");
    g.resolve(warlord, &COMMAND, None);
    let d = g.pass_until(DecisionKind::Attacker);
    assert!(offers_only(&d, &[bander, bear, raider]), "{d:?}");
    verify_all_paths(&g.s, &g.t);
    let aim = chosen(&mut g, bander);
    let [p1, p2] = PLAYERS;
    assert_eq!(options(&aim), [p1, p2, in_band(bander, bander)]);
    g.pick(&aim, in_band(bander, bander));
    let aim = g.decide();
    assert_eq!(who(&aim), (DecisionKind::AttackTarget, Seat::P0, Seat::P0));
    assert_eq!(options(&aim), PLAYERS);
    g.pick(&aim, p2);
    let d = g.pass_until(DecisionKind::Attacker);
    assert!(offers_only(&d, &[bear, raider]), "{d:?}");
    let aim = chosen(&mut g, bear);
    assert_eq!(options(&aim), [p1, p2, in_band(bear, bander)]);
    g.pick(&aim, in_band(bear, bander));
    // A band has at most one creature without banding, so the raider can't join.
    let aim = chosen(&mut g, raider);
    assert_eq!(options(&aim), PLAYERS);
    g.pick(&aim, p1);
    g.decide();
    for (creature, band, player) in [
        (bander, Some(bander), Seat::P2),
        (bear, Some(bander), Seat::P2),
        (raider, None, Seat::P1),
    ] {
        assert_eq!(g.s.combat_band(creature), band);
        assert_eq!(g.s.defending_player(creature), Some(player));
        assert!(attacked_this_turn(&g, creature));
    }
}

/// P1 may choose the creature without banding first. The one with banding then forms a band with it.
#[test]
fn a_band_does_not_depend_on_the_order_the_creatures_were_chosen_in() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let warlord = g.put(Seat::P1, "Test Warlord");
    let bear = g.put(Seat::P0, "Test Bear");
    let bander = g.put(Seat::P0, "Test Bander");
    g.resolve(warlord, &COMMAND, None);
    let aim = chosen(&mut g, bear);
    assert_eq!(options(&aim), PLAYERS);
    g.pick(&aim, Opt::AttackPlayer(Seat::P2));
    let aim = chosen(&mut g, bander);
    assert!(options(&aim).contains(&in_band(bander, bear)), "{aim:?}");
    g.pick(&aim, in_band(bander, bear));
    g.decide();
    for creature in [bear, bander] {
        assert_eq!(g.s.combat_band(creature), Some(bear));
        assert_eq!(g.s.defending_player(creature), Some(Seat::P2));
    }
}

/// A band that attacks a player whom P0 can't pay to attack with one more creature is not offered,
/// and an attack that P0 refuses to pay for leaves no band behind.
#[test]
fn a_band_is_offered_only_where_the_creature_could_attack() {
    for lands in [2, 4] {
        let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
        let warlord = g.put(Seat::P1, "Test Warlord");
        let bander = g.put(Seat::P0, "Test Bander");
        let bear = g.put(Seat::P0, "Test Bear");
        g.put(Seat::P2, "Test Toll");
        for _ in 0..lands {
            g.put(Seat::P0, "Test Land");
        }
        g.resolve(warlord, &COMMAND, None);
        let aim = chosen(&mut g, bander);
        g.pick(&aim, in_band(bander, bander));
        let aim = g.decide();
        g.pick(&aim, Opt::AttackPlayer(Seat::P2));
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(&d, Opt::attack(bear));
        let d = g.decide();
        if lands == 2 {
            // One player is left for the bear to attack, so P0 is not asked, and no band attacks them.
            assert_eq!(g.s.defending_player(bear), Some(Seat::P1));
            assert_eq!(g.s.combat_band(bear), None);
            continue;
        }
        g.pick(&d, in_band(bear, bander));
        let d = g.decide();
        assert_eq!(who(&d), (DecisionKind::YesNo, Seat::P0, Seat::P0));
        g.pick(&d, Opt::No);
        assert_eq!(g.s.band_members().count(), 0);
    }
}
