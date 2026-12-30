//! "This creature can't attack or block unless you tap an untapped creature you control not declared
//! as an attacking or blocking creature this combat." and "This turn, creatures can't attack unless
//! their controller pays {X} for each attacking creature they control." on seeded boards against the
//! enumerating reference, and in single declarations.

use super::super::Game;
use super::{choose, options, to_attackers};
use crate::facade::card::{
    Ability, CardDef, Cost, CostPart, Face, Keywords, ManaCost, ManaSet, Objects, Players,
    RuleChange, Types,
};
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{Pending, TurnStep};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Opt, Replay, Step, apply, next,
};
use vellum_card::effect::build::change_rule;
use vellum_card::{Amount, Duration, Filter, Governed, Purpose, When};
use vellum_kernel::format::Format;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static TAPS: RuleChange = rule(Governed::AttackOrBlockCostPart(&CostPart::tap_n(
    Filter::Types(Types::CREATURE),
    1,
)));
static TAPS_TWO: RuleChange = rule(Governed::AttackOrBlockCostPart(&CostPart::tap_n(
    Filter::Types(Types::CREATURE),
    2,
)));
static MUST_ATTACK: RuleChange = rule(Governed::MustAttack(Objects::This));
static MUST_BLOCK: RuleChange = rule(Governed::BlocksAnyIfAble(Objects::This));
static LURES: RuleChange = rule(Governed::MustBlock(Objects::This));
static BAITS: RuleChange = rule(Governed::MustBeBlocked(Objects::This));
static WAR_TAX: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::AttackCostAnywhereBy(&Amount::Fixed(1)))
};

static NOT_ALONE: RuleChange = rule(Governed::Alone {
    attack: true,
    block: true,
    creatures: Objects::This,
});
/// "Creatures can't block unless their controller pays {1} for each of those creatures."
static BLOCK_TAX: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::BlockCost(ManaCost::generic(1)))
};
const BLUE: ManaSet = ManaSet {
    colors: 1 << 1,
    amount: 1,
};

const fn creature(keywords: Keywords, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 4)
        .keywords(keywords)
        .abilities(abilities)
}

const NONE: Keywords = Keywords::NONE;
static GOLEM: CardDef =
    vellum_card::card("Golem", &[creature(NONE, &[Ability::rule_change(&TAPS)])]);
static COLOSSUS: CardDef = vellum_card::card(
    "Colossus",
    &[creature(NONE, &[Ability::rule_change(&TAPS_TWO)])],
);
static ZEALOT: CardDef = vellum_card::card(
    "Zealot",
    &[creature(
        NONE,
        &[
            Ability::rule_change(&TAPS),
            Ability::rule_change(&MUST_ATTACK),
            Ability::rule_change(&MUST_BLOCK),
        ],
    )],
);
static RECKLESS: CardDef = vellum_card::card(
    "Reckless",
    &[creature(
        NONE,
        &[
            Ability::rule_change(&MUST_ATTACK),
            Ability::rule_change(&MUST_BLOCK),
        ],
    )],
);
static LURE: CardDef =
    vellum_card::card("Lure", &[creature(NONE, &[Ability::rule_change(&LURES)])]);
static BAIT: CardDef =
    vellum_card::card("Bait", &[creature(NONE, &[Ability::rule_change(&BAITS)])]);
static MENACER: CardDef = vellum_card::card("Menacer", &[creature(Keywords::MENACE, &[])]);
static PLAIN: CardDef = vellum_card::card("Plain", &[creature(NONE, &[])]);
static ELF: CardDef = vellum_card::card("Elf", &[creature(NONE, &[Ability::tap_for_mana(BLUE)])]);
static LONER: CardDef = vellum_card::card(
    "Loner",
    &[creature(NONE, &[Ability::rule_change(&NOT_ALONE)])],
);
static TAX: CardDef = vellum_card::card(
    "Tax",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE))
            .effect(&change_rule(&WAR_TAX, Duration::EndOfTurn))])],
);
static ISLE: CardDef = vellum_card::card(
    "Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(BLUE)])],
);
static BLOCK_TOLL: CardDef = vellum_card::card(
    "Block Toll",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&BLOCK_TAX)])],
);

static CARDS: CardTable = CardTable::new(&[
    &GOLEM,
    &COLOSSUS,
    &ZEALOT,
    &RECKLESS,
    &LURE,
    &BAIT,
    &MENACER,
    &PLAIN,
    &TAX,
    &ISLE,
    &ELF,
    &LONER,
    &BLOCK_TOLL,
]);

const DECK: &Decklist = &[
    (4, "Golem"),
    (4, "Colossus"),
    (4, "Zealot"),
    (4, "Reckless"),
    (4, "Lure"),
    (4, "Bait"),
    (4, "Menacer"),
    (8, "Plain"),
    (4, "Tax"),
    (20, "Isle"),
    (6, "Elf"),
    (4, "Loner"),
    (2, "Block Toll"),
];

const CREATURES: &[&str] = &[
    "Golem", "Golem", "Golem", "Colossus", "Zealot", "Reckless", "Lure", "Bait", "Menacer",
    "Plain", "Plain",
];

fn game(seed: u64) -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("a test table");
    Game::with_table(t, seed)
}

/// Passes priority until something else is asked.
fn decision(g: &mut Game) -> Decision {
    loop {
        let d = g.decide();
        if d.kind != DecisionKind::Priority {
            return d;
        }
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
}

/// Plays seeded boards on which `taxes` chances in four put a tax in force once or twice, and checks
/// every declaration offered against the reference. Gives how many declarations of each kind there were
/// and how many asked what pays.
fn play(boards: std::ops::Range<u64>, taxes: usize, creatures: &[&str]) -> [u32; 4] {
    let mut seen = [0; 4];
    for seed in boards {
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
                let creature = creatures[random(creatures.len())];
                // Shown only when the test fails.
                println!("seed {seed}: {player:?} has {creature}");
                g.put(player, creature);
            }
        }
        let mut activations = 0;
        if random(4) < taxes {
            g.put(g.attacker, "Tax");
            activations = 1 + random(2);
            let lands = random(5);
            println!("seed {seed}: {activations} taxes, {lands} lands");
            for _ in 0..lands {
                g.put(g.attacker, "Isle");
            }
        }
        if taxes > 0 && random(3) == 0 {
            println!("seed {seed}: blocking costs mana");
            g.put(g.defender(), "Block Toll");
        }
        let mut verified = false;
        for _ in 0..80 {
            let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
                break;
            };
            let asks = [
                matches!(g.s.pending(), Pending::PayingPartsToAttack { .. }),
                matches!(g.s.pending(), Pending::PayingPartsToBlock { .. }),
            ];
            let mut pick = 0;
            if d.kind == DecisionKind::Priority {
                let tax = (d.candidates.options()).position(|o| matches!(o, Opt::Activate { .. }));
                if let Some(tax) = tax.filter(|_| activations > 0) {
                    activations -= 1;
                    pick = tax;
                }
            } else {
                if d.kind == DecisionKind::Attacker && !verified {
                    verify_all_paths(&g.s, &g.t);
                    seen[0] += 1;
                    verified = true;
                }
                if d.kind == DecisionKind::Blocker {
                    verify_all_paths(&g.s, &g.t);
                    seen[1] += 1;
                }
                seen[2] += u32::from(asks[0]);
                seen[3] += u32::from(asks[1]);
                pick = random(d.len());
            }
            let pick = u16::try_from(pick).expect("few options");
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick));
            if g.s.turn().step() == TurnStep::PostcombatMain {
                break;
            }
        }
    }
    seen
}

#[test]
fn seeded_boards_with_tapping_costs_match_the_enumerating_reference() {
    let seen = play(0..300, 0, CREATURES);
    let [attacks, blocks, paid, paid_to_block] = seen;
    assert!(
        attacks >= 200 && blocks >= 100 && paid >= 20 && paid_to_block >= 10,
        "{seen:?}"
    );
}

#[test]
fn seeded_boards_with_a_tax_wherever_creatures_attack_match_the_enumerating_reference() {
    let seen = play(1000..1200, 3, &["Plain", "Plain", "Reckless", "Golem"]);
    assert!(seen[0] >= 100 && seen[1] >= 20, "{seen:?}");
}

/// Creatures that make mana may be needed for the tax and for the tapping at once.
#[test]
fn seeded_boards_where_creatures_pay_both_ways_match_the_enumerating_reference() {
    let creatures = &[
        "Golem", "Golem", "Elf", "Elf", "Elf", "Plain", "Reckless", "Loner",
    ];
    let seen = play(2000..2600, 3, creatures);
    assert!(
        seen[0] >= 200 && seen[1] >= 50 && seen[2] >= 20 && seen[3] >= 5,
        "{seen:?}"
    );
}

/// The only creature that could be tapped for the Golem is the only one that makes the mana.
#[test]
fn one_creature_is_not_tapped_for_mana_and_for_the_cost() {
    let mut g = game(4);
    let me = g.attacker;
    let golem = g.put(me, "Golem");
    let elf = g.put(me, "Elf");
    let tax = g.put(me, "Tax");
    loop {
        let d = g.decide();
        if let Some(at) = options(&d)
            .iter()
            .position(|o| matches!(o, Opt::Activate { slot, .. } if *slot == tax))
        {
            let at = u16::try_from(at).expect("few options");
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(at));
            break;
        }
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
    let other = g.put(me, "Plain");
    let d = to_attackers(&mut g);
    choose(&mut g, &d, Opt::attack(golem));
    // Neither other creature may attack now, so the declaration ends by itself.
    super::super::stop_at(&mut g, TurnStep::DeclareAttackers);
    assert!(g.s.object(golem).is_attacking());
    assert!(g.s.object(other).is_tapped() && g.s.object(elf).is_tapped());
}

/// "You have to tap a different creature which is not being declared as an attacker or blocker."
#[test]
fn the_creature_tapped_is_not_an_attacker() {
    let mut g = game(1);
    let me = g.attacker;
    let golem = g.put(me, "Golem");
    let plain = g.put(me, "Plain");
    let d = to_attackers(&mut g);
    assert!(options(&d).contains(&Opt::attack(plain)));
    choose(&mut g, &d, Opt::attack(golem));
    // The declaration ends by itself, since nothing else can attack.
    super::super::stop_at(&mut g, TurnStep::DeclareAttackers);
    assert!(g.s.object(golem).is_attacking());
    assert!(g.s.object(plain).is_tapped() && !g.s.object(plain).is_attacking());
}

/// Alone, or beside a creature that already attacks, it can't attack.
#[test]
fn without_another_creature_to_tap_it_stays_home() {
    let mut g = game(2);
    let me = g.attacker;
    let golem = g.put(me, "Golem");
    let plain = g.put(me, "Plain");
    let d = to_attackers(&mut g);
    choose(&mut g, &d, Opt::attack(plain));
    super::super::stop_at(&mut g, TurnStep::DeclareAttackers);
    assert!(!g.s.object(golem).is_attacking());
}

/// The defending player picks which of two creatures to tap once the blocks are declared, and the
/// creature that has to be free for it can't block.
#[test]
fn a_blocker_is_paid_for_by_tapping_a_creature_that_does_not_block() {
    let mut g = game(3);
    let (me, them) = (g.attacker, g.defender());
    let attacker = g.put(me, "Plain");
    let golem = g.put(them, "Golem");
    let idle = [g.put(them, "Plain"), g.put(them, "Bait")];
    let d = to_attackers(&mut g);
    choose(&mut g, &d, Opt::attack(attacker));
    let d = decision(&mut g);
    assert_eq!(d.kind, DecisionKind::Blocker, "{d:?}");
    choose(&mut g, &d, Opt::Block(golem));
    let d = decision(&mut g);
    choose(&mut g, &d, Opt::Done);
    let d = g.decide();
    assert!(matches!(g.s.pending(), Pending::PayingPartsToBlock { .. }));
    assert_eq!(
        (d.player, d.kind, d.len()),
        (them, DecisionKind::ChooseObject, 2),
        "{d:?}"
    );
    assert_eq!(d.prompt.purpose, Purpose::TapCost);
    g.pick_object(DecisionKind::ChooseObject, idle[1]);
    assert!(g.s.object(idle[1]).is_tapped() && !g.s.object(idle[0]).is_tapped());
    assert!(g.s.object(golem).blocks(attacker));
}

/// A creature that can't attack alone has no company in one that would have to tap it.
#[test]
fn a_golem_is_no_company_for_the_creature_it_would_tap() {
    let mut g = game(5);
    let me = g.attacker;
    let golem = g.put(me, "Golem");
    let loner = g.put(me, "Loner");
    let d = to_attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(golem)], "{loner:?}");
}
