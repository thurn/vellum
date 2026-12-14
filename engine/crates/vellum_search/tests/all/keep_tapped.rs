//! The rollout policy's answer to the untap step's question of which permanents stay tapped
//! (`Purpose::KeepTapped`): it keeps Rubinia Soulsinger tapped while it holds a creature "for
//! as long as you control Rubinia Soulsinger and Rubinia Soulsinger remains tapped", and
//! untaps it when it holds none.

use vellum_cards::{CARDS, names, props};
use vellum_engine::card::Purpose;
use vellum_engine::event::Sink;
use vellum_engine::zone::Place;
use vellum_engine::{
    Choice, DecisionKind, Decklist, Format, GameTable, Opt, Profile, Replay, Scratch, Seat, Slot,
    State, Step, Zone, ZoneKey, apply, next, observe,
};
use vellum_search::RolloutPolicy;

use super::Other;

const DECK: &Decklist = &[
    (1, names::RUBINIA_SOULSINGER),
    (1, props::VANILLA.card),
    (38, names::ISLAND),
];

fn named(t: &GameTable, s: &State, player: Seat, name: &str) -> Slot {
    let cards =
        s.zone(ZoneKey::Of(player, Zone::Library)) | s.zone(ZoneKey::Of(player, Zone::Hand));
    Slot::all()
        .find(|&slot| cards.contains(slot) && s.definition_name(t, slot) == name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Plays a game in which the first player's Rubinia Soulsinger is tapped, by its ability
/// taking the other player's creature if `steals`, and otherwise by hand, up to the first
/// player's next untap step, whose question the rollout policy answers. Returns whether
/// Rubinia is still tapped after it, and who controls the creature.
fn next_untap(steals: bool) -> (bool, bool) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let policy = RolloutPolicy::new(&t);
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    let me = loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended before it began");
        };
        if d.kind == DecisionKind::Priority {
            break d.player;
        }
        let keep = (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c) == Some(Opt::Keep))
            .unwrap_or(Choice(0));
        apply(&mut s, &t, &mut x, &mut Replay, keep);
    };
    let them = me.other();
    let rubinia = named(&t, &s, me, names::RUBINIA_SOULSINGER);
    let creature = named(&t, &s, them, props::VANILLA.card);
    for slot in [rubinia, creature] {
        s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        s.board().set_sick(slot, false);
    }
    if !steals {
        s.board().set_tapped(rubinia, true);
    }
    let mut asked = 0;
    let mut activated = !steals;
    for _ in 0..400 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if asked > 0 && d.prompt.purpose != Purpose::KeepTapped {
            break;
        }
        let option = |wanted: &dyn Fn(Opt) -> bool| {
            (0..d.len())
                .map(|i| Choice(i as u16))
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        let choice = if d.prompt.purpose == Purpose::KeepTapped {
            assert_eq!(d.player, me);
            asked += 1;
            policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d)
        } else if !activated && d.kind == DecisionKind::Priority && d.player == me {
            activated = true;
            option(&|o| matches!(o, Opt::Activate { slot, .. } if slot == rubinia))
                .expect("Rubinia's ability is offered")
        } else if d.kind == DecisionKind::Target {
            (0..d.len())
                .map(|i| Choice(i as u16))
                .find(|&c| {
                    d.candidates.object(c) == Some(creature)
                        || d.candidates.option(c) == Some(Opt::Object(creature))
                })
                .expect("the creature is a target")
        } else if d.kind == DecisionKind::Priority {
            option(&|o| o == Opt::Pass).expect("passing is offered")
        } else if d.kind == DecisionKind::Attacker {
            option(&|o| o == Opt::Done).unwrap_or(Choice(0))
        } else {
            Choice(0)
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    assert_eq!(asked, 1, "the untap step asked once");
    (s.object(rubinia).is_tapped(), s.controller(creature) == me)
}

#[test]
fn a_rollout_keeps_a_source_that_holds_a_creature_tapped() {
    assert_eq!(next_untap(true), (true, true));
}

#[test]
fn a_rollout_untaps_a_source_that_holds_nothing() {
    assert_eq!(next_untap(false), (false, false));
}
