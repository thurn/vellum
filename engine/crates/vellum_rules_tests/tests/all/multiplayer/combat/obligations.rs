//! Creatures goaded by several players at once that are no longer goaded (CR 701.15a), and a
//! creature that "can't attack you or a permanent you control, and can't block creatures you
//! control" for as long as it has a counter (CR 508.1c, CR 509.1b, CR 611.2b).

use super::*;
use vellum_card::effect::build::{add_counters, goad, sequence, target, those};
use vellum_card::{CounterKind, DesignationEffect, KeywordEffect};

const WHILE_BOUND: Duration = Duration::WhileAffectedHas(CounterKind::Duty);

/// Goads the target, keeps it from attacking or blocking the controller's side while it has a duty
/// counter, which this puts on it.
static OBLIGE: Ability = Ability::activated(Cost::NONE)
    .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
    .effect(&sequence(&[
        add_counters(target(), CounterKind::Duty, 1),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::GoadedMatching(those()),
                when: When::AsUsual,
            },
            WHILE_BOUND,
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::AttackYouOrYourPermanents(those()),
                when: When::Never,
            },
            WHILE_BOUND,
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksOnly {
                    blockers: those(),
                    attackers: &Filter::Not(&Filter::Whose(&Players::You)),
                },
                when: When::AsUsual,
            },
            WHILE_BOUND,
        ),
    ]));
pub(super) static BOND: CardDef = vellum_card::card(
    "Test Obligation",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[OBLIGE])],
);

static GOAD: Ability = Ability::activated(Cost::NONE)
    .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
    .effect(&goad(target()));
pub(super) static PROD: CardDef = vellum_card::card(
    "Test Prod",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[GOAD])],
);

static CALM: Ability =
    Ability::activated(Cost::NONE).effect(&Effect::Keyword(&KeywordEffect::Designation(
        DesignationEffect::Ungoad(permanents(Filter::Types(Types::CREATURE))),
    )));
pub(super) static BELL: CardDef = vellum_card::card(
    "Test Bell",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[CALM])],
);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (1, "Test Battle"),
    (1, "Test Obligation"),
    (1, "Test Prod"),
    (1, "Test Bell"),
];

fn goaders(g: &Pod, slot: Slot) -> Vec<Seat> {
    g.s.goaders_of(&g.t, slot).in_seat_order().collect()
}

/// P0's Bear, which P1's Obligation is about, in `active`'s turn of three seats.
fn bound(active: Seat) -> (Pod, Slot) {
    let mut g = pod_with(DECK, 3, active);
    let bear = g.put(Seat::P0, "Test Bear");
    let bond = g.put(Seat::P1, "Test Obligation");
    g.resolve(bond, &OBLIGE, Some(bear));
    (g, bear)
}

/// What `attacker` may attack, once its controller is asked about it.
fn aims(g: &mut Pod, attacker: Slot) -> Vec<Opt<Large>> {
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(attacker));
    g.decide().candidates.options().collect()
}

/// CR 701.15a, 701.15c: every player's goad ends at once, and a creature that an effect with a
/// duration of its own goads is still goaded by that effect's controller.
#[test]
fn a_creature_is_no_longer_goaded_by_anyone_but_a_lasting_effect() {
    let mut g = pod_with(DECK, 3, Seat::P0);
    let bear = g.put(Seat::P0, "Test Bear");
    let other = g.put(Seat::P0, "Test Bear");
    for player in [Seat::P1, Seat::P2] {
        let prod = g.put(player, "Test Prod");
        g.resolve(prod, &GOAD, Some(bear));
        g.resolve(prod, &GOAD, Some(other));
    }
    let bond = g.put(Seat::P1, "Test Obligation");
    g.resolve(bond, &OBLIGE, Some(other));
    assert_eq!(goaders(&g, bear), [Seat::P1, Seat::P2]);
    assert_eq!(goaders(&g, other), [Seat::P1, Seat::P2]);
    let bell = g.put(Seat::P0, "Test Bell");
    g.resolve(bell, &CALM, None);
    assert_eq!(goaders(&g, bear), []);
    assert_eq!(goaders(&g, other), [Seat::P1]);
}

/// CR 508.1c: a battle that P1 controls is a permanent of theirs, and the creature may attack P2.
#[test]
fn a_bound_creature_cant_attack_the_battle_its_binder_controls() {
    let (mut g, bear) = bound(Seat::P0);
    let battle = g.enter(Seat::P1, "Test Battle");
    let raider = g.put(Seat::P0, "Test Raider");
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(bear));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Attacker, "P2 is all it can attack");
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    g.pick(&d, Opt::attack(raider));
    let offered: Vec<_> = g.decide().candidates.options().collect();
    assert!(
        offered.contains(&Opt::Defender(Some(battle))),
        "{offered:?}"
    );
}

/// CR 611.2b: the whole effect ends with the last duty counter, and a later one starts nothing.
#[test]
fn an_obligation_ends_for_good_with_its_last_counter() {
    let (mut g, bear) = bound(Seat::P0);
    assert_eq!(goaders(&g, bear), [Seat::P1]);
    let at = g.s.current(g.s.object_ref(bear)).unwrap();
    let one = g.s.counters(bear).get(CounterKind::Duty);
    let _ = g.s.remove_counters(at, CounterKind::Duty, one, false);
    while crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap() {}
    g.s.add_counters(at, CounterKind::Duty, one, false).unwrap();
    assert_eq!(goaders(&g, bear), []);
    let offered = aims(&mut g, bear);
    assert_eq!(
        offered,
        [Opt::AttackPlayer(Seat::P1), Opt::AttackPlayer(Seat::P2)]
    );
}

/// CR 509.1b: the player whose creatures it can't block stays the one who controlled the effect,
/// whoever controls the creature by then, and the creatures of any other player can be blocked.
#[test]
fn a_bound_creature_blocks_only_creatures_its_binder_doesnt_control() {
    for (active, blocks) in [(Seat::P1, false), (Seat::P2, true)] {
        for taken in [false, true] {
            let (mut g, bear) = bound(active);
            let holder = if taken {
                let holder = if active == Seat::P1 {
                    Seat::P2
                } else {
                    Seat::P1
                };
                g.s.board().set_controller(bear, holder);
                crate::facade::rederive(&mut g.s, &g.t).unwrap();
                holder
            } else {
                Seat::P0
            };
            let attacker = g.put(active, "Test Bear");
            g.attack(&[(attacker, holder)]);
            let asked = loop {
                let d = g.decide();
                match d.kind {
                    DecisionKind::Blocker => break true,
                    DecisionKind::Priority if g.s.turn().step() > TurnStep::DeclareBlockers => {
                        break false;
                    }
                    DecisionKind::Priority => g.pick(&d, Opt::Pass),
                    _ => panic!("{d:?}"),
                }
            };
            assert_eq!(asked, blocks, "{active:?} attacks, taken: {taken}");
        }
    }
}
