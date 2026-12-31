//! "Creatures with flying can't attack unless their controller sacrifices a land for each creature
//! with flying they control that's attacking": a cost that an enchantment makes of every player's
//! creatures that a filter accepts, on seeded boards against the enumerating reference and in
//! single declarations.

use super::super::Game;
use super::{choose, options, pick_large, to_attackers};
use crate::facade::card::{Ability, CardDef, CostPart, Face, Keywords, Objects, Types};
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{Pending, TurnStep, Zone};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Replay, Step, apply, next,
};
use vellum_card::{Filter, Governed, Players, RuleChange, When};
use vellum_kernel::format::Format;

const LAND: CostPart = CostPart::sacrifice(Filter::Types(Types::LAND));

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

const fn permanent(types: Types, keywords: Keywords, abilities: &'static [Ability]) -> Face {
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

static FLIERS_PAY: CardDef = vellum_card::definition::card(
    "Fliers Pay",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::rule_change(
            &const {
                rule(Governed::AttackCostPart {
                    creatures: Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Keywords(Keywords::FLYING),
                        ]),
                    },
                    cost: &LAND,
                })
            },
        )],
        ..Face::EMPTY
    }],
);
static FLIER: CardDef = vellum_card::definition::card(
    "Flier",
    &[permanent(Types::CREATURE, Keywords::FLYING, &[])],
);
static WALKER: CardDef =
    vellum_card::definition::card("Walker", &[permanent(Types::CREATURE, Keywords::NONE, &[])]);
/// It owes a cost of its own beside the one that the enchantment makes.
static PAYER: CardDef = vellum_card::definition::card(
    "Payer",
    &[permanent(
        Types::CREATURE,
        Keywords::FLYING,
        &[Ability::rule_change(
            &const {
                rule(Governed::AttackCostPart {
                    creatures: Objects::This,
                    cost: &LAND,
                })
            },
        )],
    )],
);
static RECKLESS: CardDef = vellum_card::definition::card(
    "Reckless",
    &[permanent(
        Types::CREATURE,
        Keywords::FLYING,
        &[Ability::rule_change(
            &const { rule(Governed::MustAttack(Objects::This)) },
        )],
    )],
);
/// A creature that can be sacrificed for the cost, its own or another's.
static ARBOR: CardDef = vellum_card::definition::card(
    "Arbor",
    &[permanent(
        Types::CREATURE.union(Types::LAND),
        Keywords::FLYING,
        &[],
    )],
);
static FIELD: CardDef = vellum_card::definition::card(
    "Field",
    &[Face {
        types: Types::LAND,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &FLIERS_PAY,
    &FLIER,
    &WALKER,
    &PAYER,
    &RECKLESS,
    &ARBOR,
    &FIELD,
]);

const POOL: &[&str] = &[
    "Fliers Pay",
    "Flier",
    "Walker",
    "Payer",
    "Reckless",
    "Arbor",
    "Field",
    "Field",
];

const DECK: &Decklist = &[
    (4, "Fliers Pay"),
    (6, "Flier"),
    (4, "Walker"),
    (4, "Payer"),
    (4, "Reckless"),
    (4, "Arbor"),
    (10, "Field"),
];

fn table() -> GameTable {
    GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("a test table")
}

fn game(seed: u64) -> Game {
    Game::with_table(table(), seed)
}

/// Every declaration of attackers offered on 200 boards of up to five permanents a side is one the
/// reference calls legal, and every legal one is offered.
#[test]
fn seeded_boards_match_the_enumerating_reference() {
    let (mut attacks, mut paid) = (0, 0);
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
            for _ in 0..=random(5) {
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
                DecisionKind::Blocker => break,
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
        attacks >= 100 && paid >= 20,
        "{attacks} attacks, {paid} payments"
    );
}

/// The attacking player pays, though the other player controls the enchantment, once for each
/// attacker that the filter accepts. One that it doesn't accept attacks for free.
#[test]
fn each_attackers_controller_pays_for_an_opponents_enchantment() {
    let mut g = game(1);
    let (me, them) = (g.attacker, g.defender());
    g.put(them, "Fliers Pay");
    let theirs = g.put(them, "Field");
    let fliers = [g.put(me, "Flier"), g.put(me, "Flier"), g.put(me, "Flier")];
    let walker = g.put(me, "Walker");
    let fields = [g.put(me, "Field"), g.put(me, "Field")];
    for attacker in [fliers[0], walker, fliers[1]] {
        let d = to_attackers(&mut g);
        choose(&mut g, &d, Opt::attack(attacker));
    }
    let d = to_attackers(&mut g);
    assert!(
        !options(&d).contains(&Opt::attack(fliers[2])),
        "two lands pay for two attackers: {d:?}"
    );
    choose(&mut g, &d, Opt::Done);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, me));
    g.pick_object(DecisionKind::ChooseObject, fields[0]);
    if g.on_battlefield(fields[1]) {
        g.pick_object(DecisionKind::ChooseObject, fields[1]);
    }
    for field in fields {
        assert_eq!(g.s.object(field).zone(), Zone::Graveyard);
    }
    assert!(g.on_battlefield(theirs));
    super::super::stop_at(&mut g, TurnStep::DeclareAttackers);
    assert!(g.s.object(fliers[1]).is_attacking());
    assert!(g.s.object(walker).is_attacking());
}

/// Two such enchantments make two costs of one attacker, whoever controls them.
#[test]
fn two_enchantments_cost_two_lands() {
    for lands in [1, 2] {
        let mut g = game(2);
        let (me, them) = (g.attacker, g.defender());
        g.put(me, "Fliers Pay");
        g.put(them, "Fliers Pay");
        let flier = g.put(me, "Flier");
        g.put(me, "Walker");
        for _ in 0..lands {
            g.put(me, "Field");
        }
        let d = to_attackers(&mut g);
        assert_eq!(options(&d).contains(&Opt::attack(flier)), lands == 2);
    }
}

/// CR 508.1d: a requirement to attack does not make a player pay a cost to attack.
#[test]
fn a_creature_that_must_attack_may_stay_home_rather_than_pay() {
    let mut g = game(3);
    let me = g.attacker;
    g.put(me, "Fliers Pay");
    let reckless = g.put(me, "Reckless");
    g.put(me, "Field");
    let d = to_attackers(&mut g);
    let offered = options(&d);
    assert!(offered.contains(&Opt::Done), "{d:?}");
    assert!(offered.contains(&Opt::attack(reckless)), "{d:?}");
}

/// Each token of a stack owes the cost, so of five tokens with two lands to pay, two attack.
#[test]
fn tokens_of_a_stack_attack_one_at_a_time_while_lands_pay() {
    use crate::facade::profile::{Breakpoint, Profile};
    use crate::facade::replacement::event::Sink;
    use crate::facade::zone::Place;
    use crate::facade::{Candidates, Large, Scratch, State};
    use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
    use vellum_kernel::query::Copiable;

    let t = table();
    let profile = Profile {
        breakpoint: Some(Breakpoint {
            turn: 1,
            step: TurnStep::PrecombatMain,
        }),
        ..Profile::EXACT
    };
    let mut s = State::<Large>::deal(&t, 12, profile).unwrap();
    let mut x = Scratch::<Large>::new();
    while !matches!(next(&mut s, &t, &mut x, &mut Replay), Step::Decide(d) if d.kind == DecisionKind::Priority)
    {
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }
    let me = s.turn().active();
    let put = |s: &mut State<Large>, name, count| {
        let slot = LargeSlot::pool()
            .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
            .unwrap();
        let card: LargeCardIx = t.index_named(name).unwrap();
        s.make_token_stack(&t, slot, me, Copiable::of_card(card), count)
            .unwrap();
        s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        s.board().set_sick(slot, false);
        slot
    };
    put(&mut s, "Fliers Pay", 1);
    put(&mut s, "Field", 2);
    let fliers = put(&mut s, "Flier", 5);
    for _ in 0..2 {
        pick_large(
            &mut s,
            &t,
            &mut x,
            DecisionKind::Attacker,
            Opt::attack(fliers),
        );
    }
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game goes on");
    };
    if d.kind == DecisionKind::Attacker {
        let Candidates::Options(offered) = &d.candidates else {
            panic!("options for the attackers");
        };
        assert_eq!(offered.as_slice(), &[Opt::Done], "two lands pay for two");
    }
    assert_eq!(s.multiplicity(fliers), 3);
}
