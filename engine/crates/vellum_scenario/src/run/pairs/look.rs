//! Reading what a player sees of objects, options, and boards in paired games.

use std::fmt::Write as _;

use vellum_engine::card::ObjectAbility;
use vellum_engine::state::Flag;
use vellum_engine::{Choice, Decision, Large, LargeSlot, Opt, SlotId as _, Zone, ZoneKey};

use super::super::Runner;
use super::asked_position;

/// What a player sees of the object in `slot`.
pub(super) fn look(runner: &Runner<Large>, slot: LargeSlot) -> String {
    let s = &runner.s;
    let object = s.object(slot);
    if object.zone() != Zone::Battlefield {
        return format!("{} in {:?}", runner.name(slot), object.zone());
    }
    let mut state = runner.permanent_state(slot);
    if let Some(host) = &mut state.attached_to {
        host.index = 0;
    }
    let mut counters: Vec<_> = s.counters(slot).iter().map(|c| format!("{c:?}")).collect();
    counters.sort_unstable();
    let mut look = format!("{} of {:?}", runner.name(slot), s.controller(slot));
    if object.flags().has(Flag::Tapped) {
        look.push_str(", tapped");
    }
    if object.is_attacking() {
        look.push_str(", attacking");
    }
    if let Some((power, toughness)) = state.pt {
        let _ = write!(look, ", {power}/{toughness}");
    }
    if state.damage > 0 {
        let _ = write!(look, ", damage {}", state.damage);
    }
    if !counters.is_empty() {
        let _ = write!(look, ", {}", counters.join(" "));
    }
    if !state.keywords.is_empty() {
        let _ = write!(look, ", {:?}", state.keywords);
    }
    if let Some(host) = state.attached_to {
        let _ = write!(look, ", on {:?}", host.name);
    }
    let given = s.copiable(slot).given_abilities(&runner.t).count();
    if given > 0 {
        let _ = write!(look, ", +{given} copied abilities");
    }
    // Two tokens that differ only in which permanents each has phased out read alike without this,
    // so paired-game TriggerOrder can pick one in one game and the other in the other.
    if runner
        .t
        .can(vellum_engine::table::Capability::ReadsPhasedOutWith)
    {
        let phased_out = s.linked(
            vellum_engine::memos::LinkKind::PhasedOutWith,
            s.object_ref(slot),
        );
        if !phased_out.is_empty() {
            let mut names: Vec<_> = s
                .battlefield()
                .iter()
                .copied()
                .filter(|&p| phased_out.contains(p))
                .map(|p| format!("{} of {:?}", runner.name(p), s.controller(p)))
                .collect();
            names.sort_unstable();
            if !names.is_empty() {
                let _ = write!(look, ", phased out {}", names.join(", "));
            }
        }
    }
    format!("<{look}>")
}

/// The option or object at `choice`, with what each object in it looks like for its slot.
fn read(runner: &Runner<Large>, d: &Decision<Large>, choice: Choice) -> String {
    let Some(option) = d.candidates.option(choice) else {
        return match d.candidates.object(choice) {
            Some(slot) => look(runner, slot),
            None => format!("{choice:?}"),
        };
    };
    match option {
        // A waiting trigger is named by its ability and, where its source is still on the
        // battlefield, what that source looks like. Its index says only how many wait.
        Opt::Trigger(i) => match runner.s.triggers().get(Into::<usize>::into(i)) {
            Some(trigger) => {
                let name = runner.t.def(trigger.of.card).face_name(trigger.of.face);
                let amount = if trigger.info.amount > 0 {
                    format!(" ({})", trigger.info.amount)
                } else {
                    String::new()
                };
                match trigger.of.source {
                    Some(source) if runner.s.permanent(source).is_some() => format!(
                        "trigger {:?} of {name} from {}{amount}",
                        trigger.of.ability,
                        look(runner, source.slot),
                    ),
                    _ => format!("trigger {:?} of {name}{amount}", trigger.of.ability),
                }
            }
            None => format!("{option:?}"),
        },
        // An ability on the stack is named likewise: a batch is one entry where alike
        // abilities are several.
        Opt::Ability(i) => match runner.s.stack().get(Into::<usize>::into(i)) {
            Some(entry) => format!(
                "{:?}'s ability {:?} of {} on the stack",
                entry.controller(),
                entry.ability_in(&runner.t),
                runner.t.def(entry.card()).face_name(entry.face())
            ),
            None => format!("{option:?}"),
        },
        // Each of several alike lenders gives the same ability under a number of its own.
        Opt::Activate {
            slot,
            ability: ability @ ObjectAbility::Lent(..),
        } => {
            let lent = runner
                .s
                .abilities(&runner.t, slot)
                .find(|(of, _)| *of == ability)
                .map(|(_, ability)| format!("{ability:?}"));
            format!(
                "activate on {} the lent ability {}",
                look(runner, slot),
                lent.unwrap_or_default()
            )
        }
        _ => {
            let text = format!("{option:?}");
            let mut out = String::new();
            let mut rest = text.as_str();
            while let Some((before, after)) = rest.split_once("Slot(") {
                let Some((index, after)) = after.split_once(')') else {
                    break;
                };
                out.push_str(before);
                match index.parse() {
                    Ok(index) => out.push_str(&look(runner, LargeSlot::from_index(index))),
                    Err(_) => out.push_str(index),
                }
                rest = after;
            }
            out.push_str(rest);
            out
        }
    }
}

/// [`read`]s each option of `d`. A resolution that stops at a question leaves the state as it was
/// before it began, so the options are read in the position the question is asked in: a token that
/// left its stack for an earlier answer is an object only there.
pub(super) fn options(runner: &mut Runner<Large>, d: &Decision<Large>) -> Vec<String> {
    let committed =
        asked_position(&runner.t, &runner.s).map(|shown| std::mem::replace(&mut runner.s, *shown));
    let options = (0..d.len())
        .map(|i| read(runner, d, Choice::at(i)))
        .collect();
    if let Some(committed) = committed {
        runner.s = committed;
    }
    options
}

/// The permanents and the numbers that the games must agree on, in an order that says nothing
/// of slots. A token stack counts as that many permanents.
pub(super) fn sight(runner: &Runner<Large>) -> Vec<String> {
    let s = &runner.s;
    let mut facts = Vec::new();
    for &slot in s.battlefield() {
        let fact = look(runner, slot);
        for _ in 0..s.multiplicity(slot) {
            facts.push(fact.clone());
        }
    }
    for player in s.seated().in_seat_order() {
        facts.push(format!("{player:?} life {:?}", s.player(player).life()));
        for zone in [Zone::Library, Zone::Hand, Zone::Graveyard, Zone::Exile] {
            // Skip transient tokens awaiting CR 704.5d (e.g. during Pending::ArrangePiles
            // before SBAs run): leaving the battlefield resets a token stack's multiplicity to
            // 1, so a departed stack occupies one slot where separate tokens occupy several.
            // Prepared copies in exile persist under CR 723.3c and are still counted.
            let cards = s
                .zone(ZoneKey::Of(player, zone))
                .filter(|slot| {
                    !s.object(slot).is_token()
                        || (zone == Zone::Exile && s.prepare_source(slot).is_some())
                })
                .count();
            facts.push(format!("{player:?} {zone:?} holds {cards}"));
        }
    }
    facts.sort_unstable();
    facts
}

/// `facts` without the damage on each permanent. Over a whole game, combat damage that no one
/// is asked to divide, or that is divided one creature at a time, follows the order of the
/// slots, which the two games number differently. So a difference in damage alone ends the
/// games there as a random pick does.
pub(super) fn undamaged(facts: &[String]) -> Vec<String> {
    let mut facts: Vec<String> = facts
        .iter()
        .map(|fact| match fact.split_once(", damage ") {
            Some((before, after)) => {
                let end = after.find([',', '>']).unwrap_or(after.len());
                format!("{before}{}", &after[end..])
            }
            None => fact.clone(),
        })
        .collect();
    facts.sort_unstable();
    facts
}

/// The amounts of damage marked on the permanents of `facts`, least first. Where no player is
/// asked, which of two alike blockers an attacker damages goes by slot (see CR 510.1c), so games
/// that agree on the amounts and on all else are alike after a block.
pub(super) fn damages(facts: &[String]) -> Vec<&str> {
    let mut amounts: Vec<&str> = (facts.iter())
        .filter_map(|fact| fact.split_once(", damage "))
        .map(|(_, rest)| rest.split([',', '>']).next().unwrap_or(rest))
        .collect();
    amounts.sort_unstable();
    amounts
}

/// The entries of `list` that `other` lacks, each as often as it is extra.
fn extra(list: &[String], other: &[String]) -> String {
    let mut unmatched = other.to_vec();
    let mut extra = list.to_vec();
    extra.retain(|entry| match unmatched.iter().position(|u| u == entry) {
        Some(i) => {
            unmatched.swap_remove(i);
            false
        }
        None => true,
    });
    extra.join("; ")
}

pub(super) fn differ(kind: &str, stacked: &[String], apart: &[String]) -> String {
    format!(
        "{kind} differ. Only with a shared slot: [{}]. Only with a slot each: [{}]",
        extra(stacked, apart),
        extra(apart, stacked)
    )
}
