//! "Target opponent chooses any number of creatures they control. During that player's next turn,
//! the chosen creatures attack if able, and other creatures can't attack. At the beginning of that
//! turn's end step, destroy each of the chosen creatures that didn't attack this turn." (CR 508.1c,
//! CR 508.1d, CR 603.7). The attack picks are checked against the enumerating reference on every path.

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::effect::build::{
    carried_object, choose_any_number, delay_in_their_next_turn, destroy, matching,
    permanents_controlled_by, sequence, target_player,
};
use vellum_card::{Prompt, Purpose};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
static THEY_ATTACK: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::MustAttack(Objects::Those),
    when: When::AsUsual,
};
static OTHERS_CANT: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::Attack(permanents(Filter::All(&[
        CREATURE,
        Filter::Not(&Filter::OneOf(&Objects::Those)),
    ]))),
    when: When::Never,
};
static CHOICE: Effect = sequence(&[
    choose_any_number(
        target_player(),
        permanents_controlled_by(&target_player(), CREATURE),
        Prompt::new(Purpose::Choose),
    ),
    change_rule(&THEY_ATTACK, Duration::DuringTheirNextTurn),
    change_rule(&OTHERS_CANT, Duration::DuringTheirNextTurn),
    delay_in_their_next_turn(1, target_player()),
]);
static OPPONENT: [TargetSpec; 1] = [TargetSpec::opponent()];
static PROPHECY: Ability = Ability::activated(Cost::mana(vellum_card::mana("{0}")))
    .targeting(&OPPONENT)
    .effect(&CHOICE);
pub(super) static PROPHET: CardDef = vellum_card::card(
    "Test Prophet",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        PROPHECY,
        Ability::triggered(&Trigger::during_their_next_turn(TurnStep::End)).effect(&destroy(
            matching(&carried_object(), Filter::Not(&Filter::AttackedThisTurn)),
        )),
    ])],
);

const PROPHET_DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (3, "Test Raider"),
    (2, "Test Prophet"),
];

/// P1 activates the Prophet in `prophet` on their own turn, aimed at P0, who chooses `chosen`.
fn choose(g: &mut Pod, prophet: Slot, chosen: &[Slot]) {
    let d = g.pass_until(DecisionKind::Priority);
    assert_eq!(d.player, Seat::P1);
    g.pick(
        &d,
        Opt::Activate {
            slot: prophet,
            ability: crate::facade::card::ObjectAbility::own(0),
        },
    );
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Target => g.pick(&d, Opt::Player(Seat::P0)),
            DecisionKind::ChooseUpTo => {
                assert_eq!(d.player, Seat::P0);
                let next = (chosen.iter().map(|&slot| Opt::Object(slot)))
                    .find(|&opt| d.candidates.options().any(|o| o == opt));
                g.pick(&d, next.unwrap_or(Opt::Done));
                if next.is_none() {
                    return;
                }
            }
            _ => g.pick(&d, Opt::Pass),
        }
    }
}

/// Passes until a turn after P0's next one, attacking whenever that is possible, and returns what
/// P0 could attack with as their attackers were declared, if they had a choice of any.
fn play_their_turn(g: &mut Pod) -> Vec<Slot> {
    let mut offered = Vec::new();
    let mut seen = false;
    loop {
        let d = g.decide();
        let active = g.s.turn().active();
        if seen && active != Seat::P0 {
            return offered;
        }
        seen |= active == Seat::P0;
        if active == Seat::P0 && d.kind == DecisionKind::Attacker && offered.is_empty() {
            verify_all_paths(&g.s, &g.t);
            offered = (d.candidates.options())
                .filter_map(|opt| match opt {
                    Opt::Attack { slot, .. } => Some(slot),
                    _ => None,
                })
                .collect();
        }
        let opt = if d.kind == DecisionKind::Priority {
            Opt::Pass
        } else {
            d.candidates.options().last().unwrap()
        };
        g.pick(&d, opt);
    }
}

fn alive(g: &Pod, slot: Slot) -> bool {
    g.s.object(slot).zone() == Zone::Battlefield
}

/// The chosen creatures must attack, and one that comes later is among the others.
#[test]
fn only_the_chosen_creatures_attack() {
    let mut g = pod_with(PROPHET_DECK, 3, Seat::P1);
    let prophet = g.put(Seat::P1, "Test Prophet");
    let bears = [g.put(Seat::P0, "Test Bear"), g.put(Seat::P0, "Test Bear")];
    let raider = g.put(Seat::P0, "Test Raider");
    choose(&mut g, prophet, &bears);
    let late = g.put(Seat::P0, "Test Raider");
    let offered = play_their_turn(&mut g);
    assert_eq!(offered.len(), 2, "{offered:?}");
    assert!(offered.iter().all(|slot| bears.contains(slot)));
    assert!(
        [bears[0], bears[1], raider, late]
            .iter()
            .all(|&slot| alive(&g, slot))
    );
}

/// It is destroyed at the end step of that turn alone, whether P0 could have attacked with it or not.
#[test]
fn a_chosen_creature_that_didnt_attack_is_destroyed_on_that_turn() {
    let mut g = pod_with(PROPHET_DECK, 3, Seat::P1);
    let prophet = g.put(Seat::P1, "Test Prophet");
    let bear = g.put(Seat::P0, "Test Bear");
    let raider = g.put(Seat::P0, "Test Raider");
    choose(&mut g, prophet, &[bear]);
    while g.s.turn().active() != Seat::P0 {
        assert!(alive(&g, bear));
        let d = g.decide();
        if g.s.turn().active() == Seat::P0 {
            break;
        }
        let opt = if d.kind == DecisionKind::Priority {
            Opt::Pass
        } else {
            Opt::Done
        };
        g.pick(&d, opt);
    }
    g.s.board().set_tapped(bear, true);
    play_their_turn(&mut g);
    assert!(!alive(&g, bear) && alive(&g, raider));
}

/// With none chosen, no creature can attack and none is destroyed.
#[test]
fn with_none_chosen_no_creature_attacks() {
    let mut g = pod_with(PROPHET_DECK, 3, Seat::P1);
    let prophet = g.put(Seat::P1, "Test Prophet");
    let bear = g.put(Seat::P0, "Test Bear");
    choose(&mut g, prophet, &[]);
    assert!(play_their_turn(&mut g).is_empty());
    assert!(alive(&g, bear));
    // The turn after that, they attack as they like.
    assert_eq!(play_their_turn(&mut g), [bear]);
}

/// Each effect leaves out the creatures chosen for it alone, so with one chosen for each, neither
/// can attack and both are destroyed.
#[test]
fn two_choices_are_kept_apart() {
    let mut g = pod_with(PROPHET_DECK, 3, Seat::P1);
    let prophets = [
        g.put(Seat::P1, "Test Prophet"),
        g.put(Seat::P1, "Test Prophet"),
    ];
    let bear = g.put(Seat::P0, "Test Bear");
    let raider = g.put(Seat::P0, "Test Raider");
    choose(&mut g, prophets[0], &[bear]);
    choose(&mut g, prophets[1], &[raider]);
    assert!(play_their_turn(&mut g).is_empty());
    assert!(!alive(&g, bear) && !alive(&g, raider));
}
