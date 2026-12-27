//! "This creature can't attack or block unless you pay {2}." on seeded boards against the
//! enumerating reference, and in single declarations.

use super::super::Game;
use super::{choose, options, to_attackers};
use crate::facade::card::{
    Ability, CardDef, Face, Keywords, ManaCost, ManaSet, Objects, Players, RuleChange, Types,
};
use crate::facade::ids::Slot;
use crate::facade::reference::verify_all_paths;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Opt, Replay, Step, apply, next,
};
use vellum_card::{Governed, When};
use vellum_kernel::format::Format;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static COSTS_TWO: RuleChange = rule(Governed::CombatCostOn(Objects::This, ManaCost::generic(2)));
static COSTS_BLUE: RuleChange = rule(Governed::CombatCostOn(
    Objects::This,
    ManaCost::new(0, [0, 1, 0, 0, 0, 0]),
));
static MUST_ATTACK: RuleChange = rule(Governed::MustAttack(Objects::This));
static MUST_BLOCK: RuleChange = rule(Governed::BlocksAnyIfAble(Objects::This));
static LURES: RuleChange = rule(Governed::MustBlock(Objects::This));
static BAITS: RuleChange = rule(Governed::MustBeBlocked(Objects::This));
static ALONE: RuleChange = rule(Governed::Alone {
    attack: true,
    block: true,
    creatures: Objects::This,
});
static ATTACK_COST: RuleChange = rule(Governed::AttackCost(ManaCost::generic(1)));
static BLOCK_COST: RuleChange = RuleChange {
    players: Players::EachPlayer,
    ..rule(Governed::BlockCost(ManaCost::generic(1)))
};

/// Blue mana, which one kind of land and the mana creature make, and red mana.
const BLUE: ManaSet = ManaSet {
    colors: 1 << 1,
    amount: 1,
};
const RED: ManaSet = ManaSet {
    colors: 1 << 3,
    amount: 1,
};

const fn creature(keywords: Keywords, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 4)
        .keywords(keywords)
        .abilities(abilities)
}
const fn other(types: Types, abilities: &'static [Ability]) -> Face {
    Face::EMPTY.types(types).abilities(abilities)
}

const NONE: Keywords = Keywords::NONE;
static PAYER: CardDef = vellum_card::card(
    "Payer",
    &[creature(NONE, &[Ability::rule_change(&COSTS_TWO)])],
);
static BLUE_PAYER: CardDef = vellum_card::card(
    "Blue Payer",
    &[creature(NONE, &[Ability::rule_change(&COSTS_BLUE)])],
);
static ZEALOT: CardDef = vellum_card::card(
    "Zealot",
    &[creature(
        NONE,
        &[
            Ability::rule_change(&COSTS_TWO),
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
static SHY: CardDef = vellum_card::card("Shy", &[creature(NONE, &[Ability::rule_change(&ALONE)])]);
static DORK: CardDef = vellum_card::card("Dork", &[creature(NONE, &[Ability::tap_for_mana(BLUE)])]);
static PLAIN: CardDef = vellum_card::card("Plain", &[creature(NONE, &[])]);
static TOLL: CardDef = vellum_card::card(
    "Toll",
    &[other(
        Types::ENCHANTMENT,
        &[Ability::rule_change(&ATTACK_COST)],
    )],
);
static USHER: CardDef = vellum_card::card(
    "Usher",
    &[other(
        Types::ENCHANTMENT,
        &[Ability::rule_change(&BLOCK_COST)],
    )],
);
static ISLE: CardDef = vellum_card::card(
    "Isle",
    &[other(Types::LAND, &[Ability::tap_for_mana(BLUE)])],
);
static PEAK: CardDef =
    vellum_card::card("Peak", &[other(Types::LAND, &[Ability::tap_for_mana(RED)])]);

static CARDS: CardTable = CardTable::new(&[
    &PAYER,
    &BLUE_PAYER,
    &ZEALOT,
    &RECKLESS,
    &LURE,
    &BAIT,
    &MENACER,
    &SHY,
    &DORK,
    &PLAIN,
    &TOLL,
    &USHER,
    &ISLE,
    &PEAK,
]);

const DECK: &Decklist = &[
    (4, "Payer"),
    (4, "Blue Payer"),
    (4, "Zealot"),
    (4, "Reckless"),
    (4, "Lure"),
    (4, "Bait"),
    (4, "Menacer"),
    (4, "Shy"),
    (4, "Dork"),
    (4, "Plain"),
    (4, "Toll"),
    (4, "Usher"),
    (6, "Isle"),
    (6, "Peak"),
];

/// Creatures come up as attackers and as blockers, those that owe a cost more often.
const CREATURES: &[&str] = &[
    "Payer",
    "Payer",
    "Blue Payer",
    "Zealot",
    "Reckless",
    "Lure",
    "Bait",
    "Menacer",
    "Menacer",
    "Shy",
    "Dork",
    "Plain",
];

fn game(seed: u64) -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("a test table");
    Game::with_table(t, seed)
}

/// Every declaration of attackers and of blockers offered on 400 seeded boards is one the reference
/// calls legal, and every legal one is offered.
#[test]
fn seeded_boards_match_the_enumerating_reference() {
    let (mut attacks, mut paid, mut blocks) = (0, 0, 0);
    for seed in 0..400u64 {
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
                let creature = CREATURES[random(CREATURES.len())];
                // Shown only when the test fails.
                println!("seed {seed}: {player:?} has {creature}");
                g.put(player, creature);
            }
            for _ in 0..random(5) {
                let land = ["Isle", "Peak"][random(2)];
                println!("seed {seed}: {player:?} has {land}");
                g.put(player, land);
            }
        }
        if random(4) == 0 {
            g.put(g.defender(), "Toll");
        }
        if random(4) == 0 {
            g.put(g.attacker, "Usher");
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
                    // Its lands tap for nothing but the attack.
                    paid += u32::from(g.s.battlefield().iter().any(|&slot| {
                        g.s.controller(slot) == g.attacker
                            && g.s.object(slot).is_tapped()
                            && !g.s.object(slot).is_attacking()
                    }));
                    break;
                }
                _ => {
                    if d.kind == DecisionKind::Attacker && !verified {
                        verify_all_paths(&g.s, &g.t);
                        attacks += 1;
                        verified = true;
                    }
                    random(d.len())
                }
            };
            let pick = u16::try_from(pick).expect("few options");
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick));
        }
    }
    assert!(
        attacks >= 300 && paid >= 20 && blocks >= 100,
        "{attacks} attacks, {paid} paid for, {blocks} blocks"
    );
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

/// See CR 508.1f: attackers tap before the cost is paid, so a creature whose mana is needed for an
/// attacker already chosen can't attack too, even one that must attack if able.
#[test]
fn a_creature_whose_mana_pays_for_an_attacker_is_no_longer_offered() {
    let mut g = game(1);
    let me = g.attacker;
    let payer = g.put(me, "Payer");
    let dork = g.put(me, "Dork");
    g.put(me, "Isle");
    let d = to_attackers(&mut g);
    assert_eq!(
        options(&d),
        [Opt::Done, Opt::attack(payer), Opt::attack(dork)]
    );
    choose(&mut g, &d, Opt::attack(dork));
    let left = to_attackers_or_done(&mut g);
    assert!(!left.contains(&Opt::attack(payer)), "{left:?}");
}

/// The options of the next pick of attackers, or none if the declaration ended unasked.
fn to_attackers_or_done(g: &mut Game) -> Vec<Opt> {
    let d = g.decide();
    if d.kind == DecisionKind::Attacker {
        options(&d)
    } else {
        Vec::new()
    }
}

/// CR 509.1c: "that player is not required to pay that cost". Two creatures that each owe {2} may
/// still block an attacker with menace together, for {4}, and neither may with less.
#[test]
fn two_creatures_that_owe_a_cost_block_a_menacing_attacker_together() {
    for lands in [3, 4] {
        let mut g = game(2);
        let (me, them) = (g.attacker, g.defender());
        let menacer = g.put(me, "Menacer");
        let payers: [Slot; 2] = [g.put(them, "Payer"), g.put(them, "Payer")];
        for _ in 0..lands {
            g.put(them, "Isle");
        }
        // Stops where the players would next act, if no blocker can be declared.
        let d = to_attackers(&mut g);
        choose(&mut g, &d, Opt::attack(menacer));
        if lands == 3 {
            g.finish_combat();
            assert_eq!(g.life(them), 19, "nothing could block");
            continue;
        }
        let d = decision(&mut g);
        assert_eq!(d.kind, DecisionKind::Blocker, "{d:?}");
        verify_all_paths(&g.s, &g.t);
        choose(&mut g, &d, Opt::Block(payers[0]));
        g.finish_combat();
        assert_eq!(g.life(them), 20, "both block");
        let tapped = (g.s.battlefield().iter())
            .filter(|&&slot| g.s.controller(slot) == them && g.s.object(slot).is_tapped())
            .count();
        assert_eq!(tapped, 4, "each blocker is paid for once");
    }
}
