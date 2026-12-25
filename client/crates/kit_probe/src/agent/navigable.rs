//! Navigable (docs/vellum-3d.md, "Interface checks"): the focus keys reach every target a
//! pointer can press, and Confirm, which presses a target at its press point, reaches it there.
//!
//! The check reads the list of focus targets (`kit_scene::targets::focus_targets`) rather than
//! the frame alone, because which targets are listed depends on the modal scope, which only the
//! owner of the layer knows. The list already leaves out what a pointer cannot press by design,
//! such as a card covered 90 percent or more, so everything left in it that is interactive must
//! be reached.

use std::collections::BTreeMap;

use super::checks::{fault, subject};
use super::fault::{Context, Fault, Rule};
use kit_frame::frame::{ElementId, Frame, Place, Role, StateBits};
use kit_scene::focus_search::nearest_each;
use kit_scene::hit::{Overlaps, bounds, hit, hit_with_overlaps, is_within};
use kit_scene::targets::{Group, Target};
use kit_ui::input::Rect;

/// A pointer may press the visible part of a scrolled row. A shown keyboard
/// or controller highlight needs the whole control, even when the visible
/// part still includes the press point. Look in the frame because the target
/// list can already have dropped a row that scrolled completely out of sight.
#[must_use]
pub fn clipped_focus(frame: &Frame, id: ElementId, context: &Context) -> Option<Fault> {
    let (index, element) = frame
        .resolved
        .iter()
        .enumerate()
        .find(|(_, element)| element.place == Place::Layer && element.id == id)?;
    let clip = element.clip?;
    if clip.encloses(bounds(element), Rect::ROUNDING) {
        return None;
    }
    let control = subject(frame, index as u32);
    Some(fault(
        Rule::Navigable,
        context,
        format!(
            "{} has focus outside its clip ({})",
            control.describe(),
            super::fault::rect_text(clip)
        ),
        vec![control],
    ))
}

/// The faults of `frame` whose focus targets in the current scope are `targets`: a fault for
/// each interactive target that no sequence of focus keys reaches from where focus starts, and
/// one for each interactive target whose press point a press would not reach.
///
/// With nothing focused, a move key reaches `initial`. Group keys can also start focus at the
/// first target of a group. From each target it reaches, the search tries the four move keys,
/// the next and previous group keys and every numbered group key. The flat layer's list
/// navigation can also move through the rows of a list from another row or the list itself.
#[must_use]
pub fn navigable(
    frame: &Frame,
    targets: &[Target],
    initial: Option<usize>,
    context: &Context,
) -> Vec<Fault> {
    navigable_with_overlaps(frame, targets, initial, context, None)
}

/// [`navigable`], reusing a spatial overlap index already built for `frame` (or for its
/// resting copy when `frame.lifted` is non-empty outside a modal sheet).
#[must_use]
pub fn navigable_with_overlaps(
    frame: &Frame,
    targets: &[Target],
    initial: Option<usize>,
    context: &Context,
    overlaps: Option<&Overlaps>,
) -> Vec<Fault> {
    let mut faults = Vec::new();
    if targets.is_empty() {
        return faults;
    }
    // Outside a modal sheet, focus targets are listed with lifted cards in the hand fan.
    let resting;
    let frame = if !frame.lifted.is_empty() && targets[0].group != Group::Sheet {
        let mut copy = frame.clone();
        copy.swap_lifted();
        resting = copy;
        &resting
    } else {
        frame
    };
    let reached = reached_targets(frame, targets, initial);
    // Where the keys lead among cards depends on where each card is. Cards on their way, as two
    // attackers mid-strike are, can leave a card between them for a moment, so an unreached
    // card is judged when nothing moves, as "reachable" judges it.
    let still = !frame
        .resolved
        .iter()
        .any(|element| element.state.has(StateBits::MOVING) || element.state.has(StateBits::HELD));
    for (target, reached) in targets.iter().zip(reached) {
        let index = target.index;
        if !frame.resolved[index as usize].interactive {
            continue;
        }
        if !reached {
            if !still && frame.resolved[index as usize].role == Role::Card {
                continue;
            }
            let subject = subject(frame, index);
            faults.push(fault(
                Rule::Navigable,
                context,
                format!("no focus key reaches {}", subject.describe()),
                vec![subject],
            ));
            continue;
        }
        let pressed = match overlaps {
            Some(overlaps) => hit_with_overlaps(frame, overlaps, target.press),
            None => hit(frame, target.press),
        };
        // Even when several cards form one target, the press point belongs to its first member.
        if pressed.is_some_and(|at| is_within(frame, at, index)) {
            continue;
        }
        let mut subjects = vec![subject(frame, index)];
        let message = match pressed {
            Some(other) => {
                subjects.push(subject(frame, other));
                format!(
                    "a press at the focus press point ({:.0},{:.0}) of {} reaches {}",
                    target.press.x,
                    target.press.y,
                    subjects[0].describe(),
                    subjects[1].describe()
                )
            }
            None => format!(
                "a press at the focus press point ({:.0},{:.0}) of {} reaches nothing",
                target.press.x,
                target.press.y,
                subjects[0].describe()
            ),
        };
        faults.push(fault(Rule::Navigable, context, message, subjects));
    }
    faults
}

struct GroupBucket {
    group: Group,
    places: Vec<usize>,
    unreached: usize,
}

fn group_targets(targets: &[Target]) -> (Vec<GroupBucket>, Vec<usize>) {
    let mut groups: Vec<GroupBucket> = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        match groups.binary_search_by_key(&target.group, |bucket| bucket.group) {
            Ok(slot) => {
                groups[slot].places.push(index);
                groups[slot].unreached += 1;
            }
            Err(slot) => groups.insert(
                slot,
                GroupBucket {
                    group: target.group,
                    places: vec![index],
                    unreached: 1,
                },
            ),
        }
    }
    let mut group_of = vec![0usize; targets.len()];
    for (slot, bucket) in groups.iter().enumerate() {
        for &place in &bucket.places {
            group_of[place] = slot;
        }
    }
    (groups, group_of)
}

fn enter_bucket(targets: &[Target], bucket: &GroupBucket, from: Option<&Target>) -> Option<usize> {
    let Some(from) = from else {
        return bucket.places.first().copied();
    };
    let origin = from.rect.centre();
    let mut best: Option<(usize, f32, (Group, ElementId))> = None;
    for &place in &bucket.places {
        let target = &targets[place];
        let distance = target.rect.centre().distance(origin);
        let key = (target.group, target.id);
        let better = best.is_none_or(|(_, best_dist, best_key)| {
            if distance < best_dist {
                true
            } else if distance > best_dist {
                false
            } else {
                key < best_key
            }
        });
        if better {
            best = Some((place, distance, key));
        }
    }
    best.map(|(place, ..)| place)
}

/// The targets reached by navigation starting with no focus.
fn reached_targets(frame: &Frame, targets: &[Target], initial: Option<usize>) -> Vec<bool> {
    // Group target indices in `Group` order so `next_group` and `jump_group` look only at one
    // group's members and skip groups whose targets are all already reached.
    let (mut groups, group_of) = group_targets(targets);
    let mut reached = vec![false; targets.len()];
    let lists: Vec<_> = targets
        .iter()
        .map(|target| row_list(frame, target.index))
        .collect();
    let mut rows = BTreeMap::<u32, Vec<usize>>::new();
    for (index, list) in lists.iter().enumerate() {
        if let Some(list) = list
            && targets[index].index != *list
        {
            rows.entry(*list).or_default().push(index);
        }
    }
    // A target is marked reached when a key first lands on it, and the keys from it are worked
    // out when it leaves `queue`. Once every target is marked, the keys from those still queued
    // can reach nothing new, so the search stops there.
    let mut landed = Vec::new();
    landed.extend(initial);
    // With nothing focused: next_group(true) enters the first group, next_group(false) enters the
    // last group, and each table group key enters its first target.
    if let Some(first) = groups.first() {
        landed.extend(enter_bucket(targets, first, None));
    }
    if groups.len() > 1
        && let Some(last) = groups.last()
    {
        landed.extend(enter_bucket(targets, last, None));
    }
    for bucket in &groups {
        if matches!(bucket.group, Group::Table(_)) {
            landed.extend(enter_bucket(targets, bucket, None));
        }
    }
    let mut queue = Vec::new();
    let mut unreached = targets.len();
    loop {
        for index in landed.drain(..) {
            if !std::mem::replace(&mut reached[index], true) {
                unreached -= 1;
                groups[group_of[index]].unreached -= 1;
                queue.push(index);
            }
        }
        if unreached == 0 {
            break;
        }
        let Some(index) = queue.pop() else {
            break;
        };
        let from = &targets[index];
        landed.extend(nearest_each(targets, from).into_iter().flatten());
        let slot = group_of[index];
        let next_slot = (slot + 1) % groups.len();
        let prev_slot = (slot + groups.len() - 1) % groups.len();
        for (bucket_slot, bucket) in groups.iter().enumerate() {
            if bucket.unreached == 0 {
                continue;
            }
            if bucket_slot == next_slot
                || bucket_slot == prev_slot
                || matches!(bucket.group, Group::Table(_))
            {
                landed.extend(enter_bucket(targets, bucket, Some(from)));
            }
        }
        // Up and Down wrap through a list's rows, scrolling where needed. Once any row or
        // the list itself is reached, all the listed rows are reachable. Expand the list once.
        if let Some(rows) = lists[index].and_then(|list| rows.remove(&list)) {
            landed.extend(rows);
        }
    }
    reached
}

/// The list a target belongs to. As in `Layer::navigate`, a nested control inside a row
/// is not itself a row. A list with focus can enter its own rows.
fn row_list(frame: &Frame, index: u32) -> Option<u32> {
    let mut at = index;
    while let Some(element) = frame.resolved.get(at as usize) {
        if element.role == Role::List {
            return Some(at);
        }
        if at != index && element.interactive {
            return None;
        }
        at = element.parent;
    }
    None
}

/// How many targets "navigable" judges: the interactive ones.
#[must_use]
pub fn judged(frame: &Frame, targets: &[Target]) -> usize {
    targets
        .iter()
        .filter(|target| frame.resolved[target.index as usize].interactive)
        .count()
}
