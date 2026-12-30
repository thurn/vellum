//! The rollout policy's answer to "you may attach it to a creature you control"
//! (`Purpose::AttachTo` asked with a way to decline): the best creature takes an Equipment, and
//! keeps it when it is asked about again.

use vellum_cards::names::{
    COLOSSAL_DREADMAW, GRIZZLY_BEARS, INVENTORY_MANAGEMENT, LEONIN_SCIMITAR, MOUNTAIN, PLAINS,
};
use vellum_engine::card::Purpose;
use vellum_engine::{Choice, DecisionKind, Opt, Replay, Scratch, Slot, Step, apply, next, observe};
use vellum_scenario::{Action, Live, P0, P1, Scenario};
use vellum_search::RolloutPolicy;

#[test]
fn a_rollout_equips_its_best_creature_and_leaves_the_equipment_there() {
    const SCENARIO: Scenario = Scenario::new("two spells that may each move an Equipment")
        .battlefield(
            P0,
            &[
                LEONIN_SCIMITAR,
                GRIZZLY_BEARS,
                COLOSSAL_DREADMAW,
                PLAINS,
                PLAINS,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[INVENTORY_MANAGEMENT, INVENTORY_MANAGEMENT])
        .library(P0, &[PLAINS; 8])
        .library(P1, &[PLAINS; 8]);
    let mut live = Live::new(&vellum_cards::CARDS, &SCENARIO).unwrap();
    live.position(Action::pass(P0)).unwrap();
    let t = live.table();
    let policy = RolloutPolicy::new(t);
    let mut s = *live.state();
    let mut x = Scratch::new();
    let mut hosts = Vec::new();
    for _ in 0..200 {
        let Step::Decide(d) = next(&mut s, t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let option = |wanted: &dyn Fn(Opt) -> bool| {
            (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        let asked = d.prompt.purpose == Purpose::AttachTo;
        let choice = if asked {
            assert_eq!(d.kind, DecisionKind::ChooseUpTo);
            policy.choose(t, observe(&s, t, &mut x, d.decider), &d)
        } else {
            option(&|o| matches!(o, Opt::Cast { .. }))
                .or_else(|| option(&|o| o == Opt::Pass))
                .unwrap_or(Choice(0))
        };
        apply(&mut s, t, &mut x, &mut Replay, choice);
        if asked {
            next(&mut s, t, &mut x, &mut Replay);
            let host = Slot::all()
                .filter(|slot| s.battlefield().contains(slot))
                .find(|&slot| s.definition_name(t, slot) == LEONIN_SCIMITAR)
                .and_then(|slot| s.object(slot).attached_to())
                .map(|host| s.definition_name(t, host));
            hosts.push(host);
            if hosts.len() == 2 {
                break;
            }
        }
    }
    assert_eq!(hosts, [Some(COLOSSAL_DREADMAW), Some(COLOSSAL_DREADMAW)]);
}
