//! "Rather than the attacking player, you assign the combat damage of each creature attacking you"
//! ([`Assigns::DividedByYou`]) of an enchantment. P0 is the active player in every game.

use vellum_card::phrases::assigns_combat_damage;
use vellum_card::{Assigns, Keywords};

use super::*;

static FORMATION_RULE: RuleChange = assigns_combat_damage(
    permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingPlayer(&Players::You),
    ])),
    Assigns::DividedByYou,
);
static FORMATION: CardDef = vellum_card::card(
    "Test Formation",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&FORMATION_RULE)])],
);
static AS_THOUGH_UNBLOCKED: RuleChange =
    assigns_combat_damage(Objects::This, Assigns::AsThoughUnblocked);

static DIVIDED_FREELY: RuleChange =
    assigns_combat_damage(Objects::This, Assigns::DividedAmongDefendingAndCreatures);

/// A creature with power 5 and toughness 9.
const fn big(keywords: Keywords) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .keywords(keywords)
        .power_toughness(5, 9)
}
static TRAMPLER: CardDef = vellum_card::card("Test Trampler", &[big(Keywords::TRAMPLE)]);
static BRUTE: CardDef = vellum_card::card("Test Brute", &[big(Keywords::NONE)]);
static TWICE: CardDef = vellum_card::card("Test Twice", &[big(Keywords::DOUBLE_STRIKE)]);
static FIRST: CardDef = vellum_card::card("Test First", &[big(Keywords::FIRST_STRIKE)]);
static RHOX: CardDef = vellum_card::card(
    "Test Rhox",
    &[big(Keywords::NONE).abilities(&[Ability::rule_change(&AS_THOUGH_UNBLOCKED)])],
);
static ORGG: CardDef = vellum_card::card(
    "Test Orgg",
    &[big(Keywords::NONE).abilities(&[Ability::rule_change(&DIVIDED_FREELY)])],
);
/// Survives ten damage.
static WALL: CardDef = vellum_card::card(
    "Test Wall",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(0, 11)],
);

static TABLE: CardTable = CardTable::new(&[
    &LAND, &BEAR, &WALKER, &HUMAN, &FORMATION, &TRAMPLER, &BRUTE, &TWICE, &FIRST, &RHOX, &ORGG,
    &WALL,
]);
const CARDS_HELD: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Walker"),
    (2, "Test Formation"),
    (2, "Test Trampler"),
    (2, "Test Brute"),
    (2, "Test Twice"),
    (2, "Test First"),
    (2, "Test Rhox"),
    (2, "Test Orgg"),
    (6, "Test Wall"),
];

/// Declares each of `attacks`, a creature, what it attacks and the creatures that block it.
fn blocked(g: &mut Pod, attacks: &[(Slot, AttackTarget<Large>, &[Slot])]) {
    let mut d = g.pass_until(DecisionKind::Attacker);
    for &(attacker, target, _) in attacks {
        g.pick(&d, Opt::attack(attacker));
        d = g.decide();
        if d.kind == DecisionKind::AttackTarget {
            let several = g.s.defending_players().count() > 1;
            let opt = match target {
                AttackTarget::Planeswalker(walker) => Opt::Defender(Some(walker)),
                AttackTarget::Player(player) if several => Opt::AttackPlayer(player),
                _ => Opt::Defender(None),
            };
            g.pick(&d, opt);
            d = g.decide();
        }
    }
    if d.kind == DecisionKind::Attacker {
        g.pick(&d, Opt::Done);
    }
    let mut left: Vec<(Slot, Slot)> = (attacks.iter())
        .flat_map(|&(attacker, _, blockers)| blockers.iter().map(move |&b| (b, attacker)))
        .collect();
    while !left.is_empty() {
        let d = g.pass_until(DecisionKind::Blocker);
        let at = (left.iter())
            .position(|&(blocker, _)| {
                (d.candidates.options()).any(|opt| opt == Opt::Block(blocker))
            })
            .expect("a creature that blocks");
        let (blocker, attacker) = left.remove(at);
        g.pick(&d, Opt::Block(blocker));
        let aim = g.decide();
        if aim.kind == DecisionKind::BlockTarget {
            let n = u16::try_from(aim.candidates.len()).unwrap();
            let i = (0..n).find(|&i| aim.candidates.object(Choice(i)) == Some(attacker));
            let choice = Choice(i.expect("the attacker may be blocked"));
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, choice);
        }
    }
}

/// The next question that isn't priority or a declaration already finished, before the combat ends.
fn asked(g: &mut Pod) -> Option<Decision<Large>> {
    loop {
        let d = g.decide();
        if g.s.turn().step() > TurnStep::CombatDamage || g.s.turn().number() > 1 {
            return None;
        }
        match d.kind {
            DecisionKind::Priority => g.pick(&d, Opt::Pass),
            DecisionKind::Blocker => g.pick(&d, Opt::Done),
            _ => return Some(d),
        }
    }
}

fn damage(g: &Pod, slot: Slot) -> i64 {
    g.s.object(slot).damage().to_i64()
}

fn life(g: &Pod, player: Seat) -> i64 {
    g.s.player(player).life().to_i64()
}

/// The amounts offered for the first creature that takes some of the damage.
fn amounts(d: &Decision<Large>) -> usize {
    assert!(
        d.candidates
            .options()
            .all(|opt| matches!(opt, Opt::Number(_))),
        "{d:?}"
    );
    d.candidates.len()
}

fn gives(g: &mut Pod, d: &Decision<Large>, n: i64) {
    let opt = (d.candidates.options())
        .find(|opt| matches!(opt, Opt::Number(amount) if amount.to_i64() == n))
        .expect("the amount");
    g.pick(d, opt);
}

/// The defending player divides a trampler's damage among its blockers, lethal or not, and none of it
/// can go to them.
#[test]
fn the_player_attacked_divides_a_tramplers_damage_among_its_blockers() {
    let mut g = pod_of(&TABLE, CARDS_HELD, 2, Seat::P0);
    g.put(Seat::P1, "Test Formation");
    let attacker = g.put(Seat::P0, "Test Trampler");
    let bears = [g.put(Seat::P1, "Test Bear"), g.put(Seat::P1, "Test Bear")];
    let wall = g.put(Seat::P1, "Test Wall");
    let before = life(&g, Seat::P1);
    let blockers = [bears[0], bears[1], wall];
    blocked(
        &mut g,
        &[(attacker, AttackTarget::Player(Seat::P1), &blockers)],
    );
    // Everything goes to the Wall, whichever creature is asked about first.
    for _ in 0..2 {
        let Some(d) = asked(&mut g) else {
            break;
        };
        assert_eq!(
            (d.kind, d.decider),
            (DecisionKind::DamageDivision, Seat::P1)
        );
        assert_eq!(amounts(&d), 6);
        let n = if d.about.contains(wall) { 5 } else { 0 };
        gives(&mut g, &d, n);
        if n == 5 {
            break;
        }
    }
    // The damage is dealt with the last answer, and is gone once the turn ends.
    assert_eq!(damage(&g, wall), 5);
    assert!(bears.iter().all(|&bear| damage(&g, bear) == 0));
    assert!(asked(&mut g).is_none());
    assert_eq!(life(&g, Seat::P1), before);
}

/// One blocker takes all of a trampler's damage unasked.
#[test]
fn a_lone_blocker_takes_all_of_a_tramplers_damage() {
    for (formation, through) in [(true, 0), (false, 3)] {
        let mut g = pod_of(&TABLE, CARDS_HELD, 2, Seat::P0);
        if formation {
            g.put(Seat::P1, "Test Formation");
        }
        let attacker = g.put(Seat::P0, "Test Trampler");
        let bear = g.put(Seat::P1, "Test Bear");
        let before = life(&g, Seat::P1);
        blocked(
            &mut g,
            &[(attacker, AttackTarget::Player(Seat::P1), &[bear])],
        );
        assert!(asked(&mut g).is_none());
        assert_eq!(life(&g, Seat::P1), before - through);
    }
}

/// The attacking player still divides the damage of a creature that attacks a planeswalker, in the
/// same combat as one that attacks its controller, and that of a creature attacking another player.
#[test]
fn only_creatures_attacking_that_player_are_theirs_to_divide() {
    let mut g = pod_of(&TABLE, CARDS_HELD, 3, Seat::P0);
    g.put(Seat::P1, "Test Formation");
    let walker = g.enter(Seat::P1, "Test Walker");
    let at_player = g.put(Seat::P0, "Test Brute");
    let at_walker = g.put(Seat::P0, "Test Trampler");
    let at_other = g.put(Seat::P0, "Test Brute");
    let walls = [(); 4].map(|()| g.put(Seat::P1, "Test Wall"));
    let others = [(); 2].map(|()| g.put(Seat::P2, "Test Wall"));
    blocked(
        &mut g,
        &[
            (at_player, AttackTarget::Player(Seat::P1), &walls[..2]),
            (at_walker, AttackTarget::Planeswalker(walker), &walls[2..]),
            (at_other, AttackTarget::Player(Seat::P2), &others),
        ],
    );
    let mut deciders = Vec::new();
    while let Some(d) = asked(&mut g) {
        assert_eq!(d.kind, DecisionKind::DamageDivision);
        let of = if walls[..2].iter().any(|&wall| d.about.contains(wall)) {
            at_player
        } else if walls[2..].iter().any(|&wall| d.about.contains(wall)) {
            at_walker
        } else {
            at_other
        };
        deciders.push((of, d.decider));
        gives(&mut g, &d, 5);
    }
    // The other player's choice comes first, so that a trampler can count it.
    assert_eq!(deciders[0], (at_player, Seat::P1));
    deciders.remove(0);
    deciders.sort_by_key(|&(of, _)| of == at_walker);
    assert_eq!(deciders, [(at_other, Seat::P0), (at_walker, Seat::P0)]);
}

/// The player divides the damage of each step anew ([CR 510.4]).
///
/// [CR 510.4]: https://yawgatog.com/resources/magic-rules/#R5104
#[test]
fn a_creature_with_double_strike_is_divided_twice_and_first_strike_once() {
    for (name, times) in [("Test Twice", 2), ("Test First", 1)] {
        let mut g = pod_of(&TABLE, CARDS_HELD, 2, Seat::P0);
        g.put(Seat::P1, "Test Formation");
        let attacker = g.put(Seat::P0, name);
        let walls = [(); 2].map(|()| g.put(Seat::P1, "Test Wall"));
        blocked(
            &mut g,
            &[(attacker, AttackTarget::Player(Seat::P1), &walls)],
        );
        for time in 1..=times {
            let d = asked(&mut g).expect("the damage of the step");
            assert_eq!(
                (d.kind, d.decider),
                (DecisionKind::DamageDivision, Seat::P1)
            );
            gives(&mut g, &d, 2);
            let dealt: i64 = walls.iter().map(|&wall| damage(&g, wall)).sum();
            assert_eq!(dealt, 5 * time);
        }
        assert!(asked(&mut g).is_none(), "{name}");
    }
}

/// "Damage assignment choices from Trample and other things which allow alternative damage
/// assignments for attacking creatures are all made by you." So whether a creature like Rhox assigns
/// its damage as though it weren't blocked is up to the player it attacks.
#[test]
fn the_player_attacked_makes_the_attackers_other_choices() {
    for (formation, decider) in [(true, Seat::P1), (false, Seat::P0)] {
        let mut g = pod_of(&TABLE, CARDS_HELD, 2, Seat::P0);
        if formation {
            g.put(Seat::P1, "Test Formation");
        }
        let attacker = g.put(Seat::P0, "Test Rhox");
        let wall = g.put(Seat::P1, "Test Wall");
        let before = life(&g, Seat::P1);
        blocked(
            &mut g,
            &[(attacker, AttackTarget::Player(Seat::P1), &[wall])],
        );
        let d = asked(&mut g).expect("whether it assigns as though unblocked");
        assert_eq!((d.kind, d.decider), (DecisionKind::YesNo, decider));
        g.pick(&d, Opt::No);
        assert!(asked(&mut g).is_none());
        assert_eq!(life(&g, Seat::P1), before);
    }
}

/// The same of a creature that nothing blocks, whose damage its controller could otherwise divide
/// among the player and their creatures.
#[test]
fn the_player_attacked_chooses_for_an_unblocked_attacker_too() {
    for (formation, decider) in [(true, Seat::P1), (false, Seat::P0)] {
        let mut g = pod_of(&TABLE, CARDS_HELD, 2, Seat::P0);
        if formation {
            g.put(Seat::P1, "Test Formation");
        }
        let attacker = g.put(Seat::P0, "Test Orgg");
        g.put(Seat::P1, "Test Wall");
        let before = life(&g, Seat::P1);
        blocked(&mut g, &[(attacker, AttackTarget::Player(Seat::P1), &[])]);
        let d = asked(&mut g).expect("whether its damage is divided");
        assert_eq!((d.kind, d.decider), (DecisionKind::YesNo, decider));
        g.pick(&d, Opt::No);
        assert!(asked(&mut g).is_none());
        assert_eq!(life(&g, Seat::P1), before - 5);
    }
}
