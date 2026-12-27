//! A creature that a restriction keeps from attacking some players (CR 508.1c), in a game with
//! other players to attack: what is left for it to attack, whether the ban is other players'
//! permanents' (`Governed::AttackYouOrYourPlaneswalkers`), and how that meets goad, a cost to
//! attack, bands and creatures put onto the battlefield attacking, or its own, which asks what
//! the defending player controls.

use super::*;
use crate::facade::card::{ManaCost, Subtypes};
use crate::facade::reference::verify_all_paths;
use vellum_card::effect::build::permanents_controlled_by;
use vellum_card::{Amount, Comparison, Condition, Keywords, Subtype};

/// "Each creature that's enchanted by an Aura you control can't attack you or planeswalkers you
/// control."
static ENCHANTED_CANT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackYouOrYourPlaneswalkers(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::EnchantedByYou,
    ]))),
    when: When::Never,
};
pub(super) static WARDER: CardDef = vellum_card::card(
    "Test Warder",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&ENCHANTED_CANT)])],
);

/// "Creatures can't attack you or planeswalkers you control."
static CREATURES_CANT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackYouOrYourPlaneswalkers(permanents(Filter::Types(Types::CREATURE))),
    when: When::Never,
};
pub(super) static HEDGE: CardDef = vellum_card::card(
    "Test Hedge",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&CREATURES_CANT)])],
);

/// "Creatures can't attack you."
static YOU_CANT_BE_ATTACKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::PlayerBeAttacked,
    when: When::Never,
};
pub(super) static REFUGE: CardDef = vellum_card::card(
    "Test Refuge",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&YOU_CANT_BE_ATTACKED)])],
);

/// An Aura with no abilities.
pub(super) static CHARM: CardDef = vellum_card::card(
    "Test Charm",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))],
);

/// "Creatures can't attack you unless their controller pays {2} for each creature they control
/// that's attacking you."
static TWO_EACH: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCost(ManaCost::generic(2)),
    when: When::AsUsual,
};
pub(super) static TOLL: CardDef = vellum_card::card(
    "Test Toll",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TWO_EACH)])],
);

pub(super) static BANDER: CardDef = vellum_card::card(
    "Test Bander",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .keywords(Keywords::BANDING)
        .power_toughness(1, 1)],
);

/// "This creature can't attack unless defending player controls an Island."
static NEEDS_ISLAND: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack(Objects::This),
    when: When::Never,
};
static NO_ISLAND: Condition = Condition::Not(&Condition::Compare(
    Amount::Count(&permanents_controlled_by(
        &Players::DefendingPlayer,
        Filter::Subtype(Subtype::Island),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
));
pub(super) static SERPENT: CardDef = vellum_card::card(
    "Test Serpent",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&NEEDS_ISLAND).only_if(&NO_ISLAND)])
        .power_toughness(5, 5)],
);

pub(super) static ISLE: CardDef = vellum_card::card(
    "Test Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Island]))],
);

/// "This creature attacks each combat if able and can't attack its owner."
pub(super) static EXILE: CardDef = vellum_card::card(
    "Test Exile",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustAttack(Objects::This),
                when: When::AsUsual,
            }),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::AttackItsOwner(Objects::This),
                when: When::Never,
            }),
        ])
        .power_toughness(4, 4)],
);

/// The Exile that P1 owns and P0 controls, in a game of `seats` seats.
fn exile(seats: usize) -> (Pod, Slot) {
    let mut g = pod(seats);
    let exile = g.put(Seat::P1, "Test Exile");
    g.s.board().set_controller(exile, Seat::P0);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    (g, exile)
}

/// P0's bear, enchanted by P1's Aura while P1 has the Warder, in a game of `seats` seats.
fn enchanted_bear(seats: usize) -> (Pod, Slot) {
    let mut g = pod(seats);
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P1, "Test Warder");
    let charm = g.put(Seat::P1, "Test Charm");
    let aura = g.s.permanent(g.s.object_ref(charm)).unwrap();
    let host = g.s.permanent(g.s.object_ref(bear)).unwrap();
    g.s.attach(aura, host);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    (g, bear)
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// CR 508.1c: P1's own planeswalker and P1 leave the list. P2, their planeswalker and a battle
/// P1 protects stay, and another creature may attack all of them.
#[test]
fn a_barred_creature_is_offered_other_players_and_battles() {
    let (mut g, bear) = enchanted_bear(4);
    let other = g.put(Seat::P0, "Test Raider");
    let barred_walker = g.enter(Seat::P1, "Test Walker");
    let walker = g.enter(Seat::P2, "Test Walker");
    // A battle that is no Siege is protected by its controller.
    let battle = g.enter(Seat::P1, "Test Battle");
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(bear));
    let aim = g.decide();
    let offered = options(&aim);
    for opt in [
        Opt::AttackPlayer(Seat::P2),
        Opt::AttackPlayer(Seat::P3),
        Opt::Defender(Some(walker)),
        Opt::Defender(Some(battle)),
    ] {
        assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
    }
    assert_eq!(offered.len(), 4, "{offered:?}");
    g.pick(&aim, Opt::Defender(Some(battle)));
    let d = g.decide();
    g.pick(&d, Opt::attack(other));
    let aim = g.decide();
    let offered = options(&aim);
    assert!(offered.contains(&Opt::AttackPlayer(Seat::P1)));
    assert!(offered.contains(&Opt::Defender(Some(barred_walker))));
}

/// "Unless some effect explicitly says otherwise, a creature that can't attack you can still attack
/// a planeswalker you control", as the ruling on Chronomantic Escape says.
#[test]
fn a_player_who_cant_be_attacked_has_planeswalkers_that_can() {
    let mut g = pod(3);
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P1, "Test Refuge");
    let walker = g.enter(Seat::P1, "Test Walker");
    let battle = g.enter(Seat::P1, "Test Battle");
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(bear));
    let offered = options(&g.decide());
    for opt in [
        Opt::AttackPlayer(Seat::P2),
        Opt::Defender(Some(walker)),
        Opt::Defender(Some(battle)),
    ] {
        assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
    }
    assert_eq!(offered.len(), 3, "{offered:?}");

    // With no other player, the planeswalker is all it can attack, so nothing asks what.
    let mut g = pod(2);
    let bear = g.put(Seat::P0, "Test Bear");
    // Another creature that could attack keeps the declaration open.
    g.put(Seat::P0, "Test Raider");
    g.put(Seat::P1, "Test Refuge");
    let walker = g.enter(Seat::P1, "Test Walker");
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(bear));
    g.decide();
    let attacked = g.s.object(bear).attack_target();
    assert_eq!(attacked, Some(AttackTarget::Planeswalker(walker)));
}

/// CR 508.1d: goaded by P2, the bear would attack P1 if it could. It can't, and it still
/// attacks if able, so it attacks P2, since requirements are obeyed "without disobeying any
/// restrictions".
#[test]
fn a_barred_creature_goaded_by_the_only_other_player_attacks_them() {
    let (mut g, bear) = enchanted_bear(3);
    let other = g.put(Seat::P0, "Test Raider");
    let goader = g.put(Seat::P2, "Test Goader");
    g.resolve(goader, &GOAD, Some(bear));
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    assert!(!options(&d).contains(&Opt::Done), "{d:?}");
    g.pick(&d, Opt::attack(bear));
    // P2 is the one target, applied without asking.
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Attacker);
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    assert_eq!(options(&d), [Opt::Done, Opt::attack(other)]);
}

/// CR 508.1d with CR 508.1h: P1 bars the bear and P2 taxes attacks, so the bear has to pay to
/// attack at all, though the Raider may attack P1 for free. Without two lands the bear is not
/// offered. With them it may attack P2, but not even goad makes P0 pay.
#[test]
fn a_barred_creature_is_offered_only_while_the_other_player_can_be_paid_for() {
    for (lands, goaded) in [(0, false), (1, true), (2, false), (2, true)] {
        let (mut g, bear) = enchanted_bear(3);
        let raider = g.put(Seat::P0, "Test Raider");
        g.put(Seat::P2, "Test Toll");
        for _ in 0..lands {
            g.put(Seat::P0, "Test Land");
        }
        if goaded {
            let goader = g.put(Seat::P1, "Test Goader");
            g.resolve(goader, &GOAD, Some(bear));
        }
        let d = g.pass_until(DecisionKind::Attacker);
        verify_all_paths(&g.s, &g.t);
        let offered = options(&d);
        assert!(offered.contains(&Opt::Done), "{offered:?}");
        assert!(offered.contains(&Opt::attack(raider)), "{offered:?}");
        assert_eq!(
            offered.contains(&Opt::attack(bear)),
            lands == 2,
            "with {lands} lands"
        );
        if lands == 2 {
            g.pick(&d, Opt::attack(bear));
            let d = g.decide();
            assert_eq!(d.kind, DecisionKind::Attacker);
            assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
            verify_all_paths(&g.s, &g.t);
        }
    }
}

/// CR 702.22d: a band attacks one player, so the bear joins a band that attacks P2 and not one
/// that attacks P1.
#[test]
fn a_barred_creature_joins_only_a_band_that_attacks_someone_else() {
    for (attacked, joins) in [(Seat::P1, false), (Seat::P2, true)] {
        let (mut g, bear) = enchanted_bear(3);
        let bander = g.put(Seat::P0, "Test Bander");
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(
            &d,
            Opt::Attack {
                slot: bander,
                band: Some(bander),
            },
        );
        let aim = g.decide();
        g.pick(&aim, Opt::AttackPlayer(attacked));
        let d = g.decide();
        let offered = options(&d);
        assert!(offered.contains(&Opt::attack(bear)), "{offered:?}");
        let joining = Opt::Attack {
            slot: bear,
            band: Some(bander),
        };
        assert_eq!(offered.contains(&joining), joins, "{offered:?}");
    }
}

/// CR 508.4c: "A creature that's put onto the battlefield attacking or that is stated to be
/// attacking isn't affected by requirements or restrictions that apply to the declaration of
/// attackers." P1 bars every creature, and a token still enters attacking P1.
#[test]
fn a_token_created_attacking_ignores_the_ban() {
    let mut g = pod(3);
    let banner = g.put(Seat::P0, "Test Banner");
    g.put(Seat::P1, "Test Hedge");
    // P1 declares blockers only if something attacks them.
    g.put(Seat::P1, "Test Bear");
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(banner));
    let d = g.pass_until(DecisionKind::Blocker);
    assert_eq!(d.player, Seat::P1);
    assert_eq!(g.s.defending_player(banner), Some(Seat::P2));
    let mut attacked: Vec<_> =
        crate::fixture_slots(g.s.zone(ZoneKey::Of(Seat::P0, Zone::Battlefield)))
            .filter(|&slot| g.s.definition_name(&g.t, slot) == "Test Human")
            .map(|human| g.s.defending_player(human))
            .collect();
    attacked.sort_unstable();
    assert_eq!(attacked, [Some(Seat::P1), Some(Seat::P2)]);
}

/// CR 508.5 with CR 802.2a: "defending player" is read for each attacker, so with only P2
/// controlling an Island the Serpent is offered P2, their planeswalker and the battle they
/// protect. P1 and P3, their planeswalkers and their battles are not offered.
#[test]
fn a_creature_needing_an_island_is_offered_only_the_players_with_one() {
    let mut g = pod(4);
    let serpent = g.put(Seat::P0, "Test Serpent");
    let other = g.put(Seat::P0, "Test Raider");
    g.put(Seat::P2, "Test Isle");
    let dry_walker = g.enter(Seat::P1, "Test Walker");
    let walker = g.enter(Seat::P2, "Test Walker");
    // A battle that is no Siege is protected by its controller.
    let dry_battle = g.enter(Seat::P1, "Test Battle");
    let battle = g.enter(Seat::P2, "Test Battle");
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(serpent));
    let aim = g.decide();
    let offered = options(&aim);
    for opt in [
        Opt::AttackPlayer(Seat::P2),
        Opt::Defender(Some(walker)),
        Opt::Defender(Some(battle)),
    ] {
        assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
    }
    assert_eq!(offered.len(), 3, "{offered:?}");
    g.pick(&aim, Opt::Defender(Some(battle)));
    let d = g.decide();
    g.pick(&d, Opt::attack(other));
    let offered = options(&g.decide());
    for opt in [
        Opt::AttackPlayer(Seat::P1),
        Opt::AttackPlayer(Seat::P3),
        Opt::Defender(Some(dry_walker)),
        Opt::Defender(Some(dry_battle)),
    ] {
        assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
    }
}

/// CR 702.22d: a band attacks one thing, so the Serpent joins a band that attacks a battle
/// only if its protector controls an Island.
#[test]
fn a_creature_needing_an_island_joins_only_a_band_it_could_attack_with() {
    for (protector, joins) in [(Seat::P1, false), (Seat::P2, true)] {
        let mut g = pod(3);
        let serpent = g.put(Seat::P0, "Test Serpent");
        let bander = g.put(Seat::P0, "Test Bander");
        g.put(Seat::P2, "Test Isle");
        let battle = g.enter(protector, "Test Battle");
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(
            &d,
            Opt::Attack {
                slot: bander,
                band: Some(bander),
            },
        );
        let aim = g.decide();
        g.pick(&aim, Opt::Defender(Some(battle)));
        let offered = options(&g.decide());
        let joining = Opt::Attack {
            slot: serpent,
            band: Some(bander),
        };
        assert_eq!(offered.contains(&joining), joins, "{offered:?}");
    }
}

/// CR 508.1c: P1 leaves the list, and P1's planeswalker and the battle they protect stay, with
/// every other player. Another creature may still attack P1.
#[test]
fn a_creature_that_cant_attack_its_owner_attacks_their_planeswalkers_and_battles() {
    let (mut g, exile) = exile(4);
    let other = g.put(Seat::P0, "Test Raider");
    let walker = g.enter(Seat::P1, "Test Walker");
    let battle = g.enter(Seat::P1, "Test Battle");
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    assert!(!options(&d).contains(&Opt::Done), "it attacks if able");
    g.pick(&d, Opt::attack(exile));
    let aim = g.decide();
    let offered = options(&aim);
    for opt in [
        Opt::AttackPlayer(Seat::P2),
        Opt::AttackPlayer(Seat::P3),
        Opt::Defender(Some(walker)),
        Opt::Defender(Some(battle)),
    ] {
        assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
    }
    assert_eq!(offered.len(), 4, "{offered:?}");
    g.pick(&aim, Opt::Defender(Some(walker)));
    let d = g.decide();
    g.pick(&d, Opt::attack(other));
    assert!(options(&g.decide()).contains(&Opt::AttackPlayer(Seat::P1)));
}

/// CR 508.1d: the requirement counts only as far as it can be obeyed "without disobeying any
/// restrictions". Against its owner alone the creature stays home, and with a planeswalker or a
/// battle of its owner's to attack it has to attack that.
#[test]
fn a_creature_that_cant_attack_its_owner_stays_home_only_with_nothing_else_to_attack() {
    for left in [None, Some("Test Walker"), Some("Test Battle")] {
        let (mut g, exile) = exile(2);
        let other = g.put(Seat::P0, "Test Raider");
        let left = left.map(|name| g.enter(Seat::P1, name));
        let d = g.pass_until(DecisionKind::Attacker);
        verify_all_paths(&g.s, &g.t);
        let offered = options(&d);
        assert!(offered.contains(&Opt::attack(other)), "{offered:?}");
        assert_eq!(offered.contains(&Opt::attack(exile)), left.is_some());
        assert_eq!(offered.contains(&Opt::Done), left.is_none());
        if let Some(left) = left {
            g.pick(&d, Opt::attack(exile));
            let d = g.decide();
            assert_eq!(d.kind, DecisionKind::Attacker, "one target, not asked");
            let target = g.s.object(exile).attack_target();
            assert!(
                target == Some(AttackTarget::Planeswalker(left))
                    || target == Some(AttackTarget::Battle(left)),
                "{target:?}"
            );
        }
    }
}

/// While its owner controls it, it has to attack the other player as any such creature does.
#[test]
fn a_creature_that_cant_attack_its_owner_attacks_others_for_its_owner() {
    let mut g = pod(2);
    let exile = g.put(Seat::P0, "Test Exile");
    let other = g.put(Seat::P0, "Test Raider");
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    let offered = options(&d);
    assert!(offered.contains(&Opt::attack(exile)), "{offered:?}");
    assert!(offered.contains(&Opt::attack(other)), "{offered:?}");
    assert!(!offered.contains(&Opt::Done), "{offered:?}");
}

/// Goaded by its owner in a game of three, it attacks the third player, and goaded by that
/// player it does too, since it can attack nobody else.
#[test]
fn a_goaded_creature_that_cant_attack_its_owner_attacks_the_player_left() {
    for by in [Seat::P1, Seat::P2] {
        let (mut g, exile) = exile(3);
        let other = g.put(Seat::P0, "Test Raider");
        let goader = g.put(by, "Test Goader");
        g.resolve(goader, &GOAD, Some(exile));
        let d = g.pass_until(DecisionKind::Attacker);
        verify_all_paths(&g.s, &g.t);
        assert!(!options(&d).contains(&Opt::Done), "{d:?}");
        g.pick(&d, Opt::attack(exile));
        let d = g.decide();
        assert_eq!(options(&d), [Opt::Done, Opt::attack(other)]);
        assert_eq!(g.s.defending_player(exile), Some(Seat::P2));
    }
}
