//! "This creature can't attack unless you return an enchantment you control to its owner's hand"
//! and "can't be blocked unless all creatures defending player controls block it", on seeded
//! boards against the enumerating reference and in single declarations.

use super::super::Game;
use super::{choose, options, to_attackers};
use crate::facade::card::{Ability, CardDef, CostPart, Face, Keywords, Objects, Types};
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{Pending, TurnStep, Zone};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Replay, Step, apply, next,
};
use vellum_card::{BlockedBy, Filter, Governed, Players, RuleChange, When};
use vellum_kernel::format::Format;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

const fn creature(name: &'static str, face: &'static [Face]) -> CardDef {
    vellum_card::definition::card(name, face)
}

const fn body(types: Types, keywords: Keywords, abilities: &'static [Ability]) -> Face {
    Face {
        types,
        power: Some(2),
        toughness: Some(2),
        keywords,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const PAYS: Governed = Governed::AttackCostPart {
    creatures: Objects::This,
    cost: &CostPart::return_to_hand(Filter::Types(Types::ENCHANTMENT)),
};
const MUST_ATTACK: Governed = Governed::MustAttack(Objects::This);
const ALL_BLOCK: Governed = Governed::BlockedBy {
    attackers: Objects::This,
    by: BlockedBy::AllDefendingCreatures,
};

static PAYER: CardDef = creature(
    "Payer",
    &[body(
        Types::CREATURE,
        Keywords::NONE,
        &[Ability::rule_change(&const { rule(PAYS) })],
    )],
);
static TITHER: CardDef = creature(
    "Tither",
    &[body(
        Types::CREATURE,
        Keywords::NONE,
        &[Ability::rule_change(
            &const {
                rule(Governed::AttackCostPart {
                    creatures: Objects::This,
                    cost: &const { CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 2) },
                })
            },
        )],
    )],
);
static ZEALOT: CardDef = creature(
    "Zealot",
    &[body(
        Types::CREATURE,
        Keywords::NONE,
        &[
            Ability::rule_change(&const { rule(PAYS) }),
            Ability::rule_change(&const { rule(MUST_ATTACK) }),
        ],
    )],
);
static RECKLESS: CardDef = creature(
    "Reckless",
    &[body(
        Types::CREATURE,
        Keywords::NONE,
        &[Ability::rule_change(&const { rule(MUST_ATTACK) })],
    )],
);
static LEVIATHAN: CardDef = creature(
    "Leviathan",
    &[body(
        Types::CREATURE,
        Keywords::NONE,
        &[Ability::rule_change(&const { rule(ALL_BLOCK) })],
    )],
);
static SHRINE: CardDef = creature(
    "Shrine",
    &[body(
        Types::CREATURE.union(Types::ENCHANTMENT),
        Keywords::NONE,
        &[],
    )],
);
static FLIER: CardDef = creature("Flier", &[body(Types::CREATURE, Keywords::FLYING, &[])]);
static VANILLA: CardDef = creature("Vanilla", &[body(Types::CREATURE, Keywords::NONE, &[])]);
static BANNER: CardDef = vellum_card::definition::card(
    "Banner",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &PAYER, &TITHER, &ZEALOT, &RECKLESS, &LEVIATHAN, &SHRINE, &FLIER, &VANILLA, &BANNER,
]);

const POOL: &[&str] = &[
    "Payer",
    "Zealot",
    "Leviathan",
    "Shrine",
    "Banner",
    "Reckless",
    "Tither",
    "Flier",
    "Vanilla",
];

const DECK: &Decklist = &[
    (4, "Payer"),
    (4, "Tither"),
    (4, "Zealot"),
    (4, "Reckless"),
    (4, "Leviathan"),
    (4, "Shrine"),
    (4, "Flier"),
    (4, "Vanilla"),
    (4, "Banner"),
];

fn game(seed: u64) -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("a test table");
    Game::with_table(t, seed)
}

/// Every declaration of attackers and of blockers offered on 200 boards of up to four permanents a
/// side is one the reference calls legal, and every legal one is offered.
#[test]
fn seeded_boards_match_the_enumerating_reference() {
    let (mut attacks, mut paid, mut blocks) = (0, 0, 0);
    for seed in 0..200u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        let mut random = |below: usize| {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            usize::try_from(rng % below as u64).expect("a small number")
        };
        let mut g = game(seed);
        for player in [g.attacker, g.defender()] {
            for _ in 0..=random(4) {
                g.put(player, POOL[random(POOL.len())]);
            }
        }
        let mut verified = false;
        for _ in 0..60 {
            let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
                break;
            };
            let pick = match d.kind {
                DecisionKind::Priority => 0,
                DecisionKind::Blocker => {
                    verify_all_paths(&g.s, &g.t);
                    blocks += 1;
                    break;
                }
                _ => {
                    if d.kind == DecisionKind::Attacker && !verified {
                        verify_all_paths(&g.s, &g.t);
                        attacks += 1;
                        verified = true;
                    }
                    paid += u32::from(matches!(g.s.pending(), Pending::PayingPartsToAttack { .. }));
                    random(d.len())
                }
            };
            let pick = u16::try_from(pick).expect("few options");
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick));
        }
    }
    assert!(
        attacks >= 120 && paid >= 20 && blocks >= 60,
        "{attacks} attacks, {paid} payments, {blocks} blocks"
    );
}

/// See CR 508.1d: a requirement to attack does not make a player pay a cost to attack.
#[test]
fn a_creature_that_must_attack_may_stay_home_rather_than_pay() {
    let mut g = game(1);
    let me = g.attacker;
    let zealot = g.put(me, "Zealot");
    g.put(me, "Banner");
    let d = to_attackers(&mut g);
    let offered = options(&d);
    assert!(offered.contains(&Opt::Done), "{d:?}");
    assert!(offered.contains(&Opt::attack(zealot)), "{d:?}");
}

/// The two creatures sacrificed for one attacker are chosen one at a time and leave together, and
/// the attacker may be one of them.
#[test]
fn a_cost_of_two_permanents_is_paid_once_both_are_chosen() {
    let mut g = game(2);
    let me = g.attacker;
    let tither = g.put(me, "Tither");
    let vanilla = g.put(me, "Vanilla");
    let flier = g.put(me, "Flier");
    let d = to_attackers(&mut g);
    choose(&mut g, &d, Opt::attack(tither));
    let d = to_attackers(&mut g);
    choose(&mut g, &d, Opt::Done);
    g.pick_object(DecisionKind::ChooseObject, vanilla);
    assert!(g.on_battlefield(vanilla), "nothing moves until all is paid");
    let d = g.decide();
    assert_eq!((d.kind, d.len()), (DecisionKind::ChooseObject, 2), "{d:?}");
    g.pick_object(DecisionKind::ChooseObject, flier);
    assert_eq!(g.s.object(vanilla).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(flier).zone(), Zone::Graveyard);
    super::super::stop_at(&mut g, TurnStep::DeclareAttackers);
    assert!(g.s.object(tither).is_attacking());
}

/// CR 509.1b: with two such attackers, every creature would have to block both, so at most one of
/// them is blocked, by all of them.
#[test]
fn of_two_attackers_that_all_must_block_one_is_blocked() {
    let mut g = game(3);
    let (me, them) = (g.attacker, g.defender());
    let attackers = [g.put(me, "Leviathan"), g.put(me, "Leviathan")];
    let blockers = [g.put(them, "Vanilla"), g.put(them, "Flier")];
    for attacker in attackers {
        let d = to_attackers(&mut g);
        choose(&mut g, &d, Opt::attack(attacker));
    }
    let d = loop {
        let d = g.decide();
        if d.kind != DecisionKind::Priority {
            break d;
        }
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    };
    assert_eq!(d.kind, DecisionKind::Blocker, "{d:?}");
    verify_all_paths(&g.s, &g.t);
    choose(&mut g, &d, Opt::Block(blockers[0]));
    let d = g.decide();
    if d.kind == DecisionKind::BlockTarget {
        g.pick_object(DecisionKind::BlockTarget, attackers[0]);
    }
    // The other one had to follow it, so the next question is how the damage is divided.
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::DamageDivision, "{d:?}");
    let blocked = |attacker| blockers.iter().all(|&b| g.s.object(b).blocks(attacker));
    assert!(
        blocked(attackers[0]) != blocked(attackers[1]),
        "one of them is blocked by both"
    );
}
