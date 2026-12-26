//! Epic queues: named, ordered lists of epics whose weights the hub works out from their places.
//!
//! The first place with an active epic gets the queue's top weight, and each later one a fixed
//! percentage of the place before it, never below a floor. An epic that is closed, parked or not
//! released yet takes no place, so when one closes the later epics move up and nobody edits a
//! weight. Before queues existed, an operator round multiplied every set epic's weight by hand
//! when the first set closed, and kept a second epic level with the heaviest by editing it too.
//!
//! Queues are part of [`crate::fleet::FleetSettings`]. A weight is worked out when it is read and
//! is never written to the ticket. An epic in a queue has no positive allocation of its own,
//! except a temporary one ([`crate::shares`] says what a weight does).

use serde::{Deserialize, Serialize};

use crate::ids::TicketId;

/// The largest weight a queue may give, the limit of every pool weight in the fleet settings.
pub const MAX_WEIGHT: u32 = 100_000;

/// A named queue's numbers and its epics in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpicQueue {
    /// The weight of the first active place.
    pub top: u32,
    /// The percentage of the place before it that each later place gets, from 1 to 100.
    pub step: u32,
    /// The least weight any place gets.
    pub floor: u32,
    /// Epics kept at place 1 with `top` weight without taking a place in `places`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<Vec<TicketId>>,
    /// The places in order. Epics in one place have the same weight.
    #[serde(default)]
    pub places: Vec<Vec<TicketId>>,
}

/// Where `ignite queue add` puts an epic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Position {
    Last,
    /// In a new place directly before this epic's.
    Before(TicketId),
    /// In this epic's place.
    Beside(TicketId),
    /// Level with the first active place, taking no place in the order.
    LevelWithFirst,
}

/// An active epic's place, counted from 1 among the places with an active epic, and the weight
/// that place has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub place: u32,
    pub weight: u32,
}

impl EpicQueue {
    /// The place and weight of each epic for which `active` is true, in order.
    pub fn weights(&self, active: impl Fn(&TicketId) -> bool) -> Vec<(&TicketId, Place)> {
        let top = Place {
            place: 1,
            weight: self.top,
        };
        let mut weights: Vec<(&TicketId, Place)> = self
            .level
            .iter()
            .flatten()
            .filter(|epic| active(epic))
            .map(|epic| (epic, top))
            .collect();
        let mut here = top;
        for place in &self.places {
            let before = weights.len();
            weights.extend(place.iter().filter(|epic| active(epic)).map(|e| (e, here)));
            if weights.len() > before {
                let next = u64::from(here.weight) * u64::from(self.step) / 100;
                here = Place {
                    place: here.place + 1,
                    weight: u32::try_from(next).unwrap_or(u32::MAX).max(self.floor),
                };
            }
        }
        weights
    }

    pub fn is_level(&self, epic: &TicketId) -> bool {
        self.level
            .as_deref()
            .is_some_and(|level| level.contains(epic))
    }

    pub fn contains(&self, epic: &TicketId) -> bool {
        self.members().any(|member| member == epic)
    }

    /// Every epic in the queue, in order, whether or not it takes a place now.
    pub fn members(&self) -> impl Iterator<Item = &TicketId> {
        self.level
            .iter()
            .flatten()
            .chain(self.places.iter().flatten())
    }

    /// Puts `epic` at `position`, taking it from its present place if it has one.
    pub fn add(&mut self, epic: &TicketId, position: &Position) -> Result<(), String> {
        if let Position::Before(other) | Position::Beside(other) = position {
            if other == epic {
                return Err(format!("{epic} cannot be placed by its own place"));
            }
            if !self.contains(other) {
                return Err(format!("{other} is not in the queue"));
            }
            if self.is_level(other) {
                return Err(format!(
                    "{other} is kept level with the first place and has no place in the order"
                ));
            }
        }
        self.remove(epic);
        let at = |other: &TicketId| {
            self.places
                .iter()
                .position(|place| place.contains(other))
                .unwrap_or(self.places.len())
        };
        match position {
            Position::Last => self.places.push(vec![epic.clone()]),
            Position::Before(other) => self.places.insert(at(other), vec![epic.clone()]),
            Position::Beside(other) => {
                let index = at(other);
                self.places[index].push(epic.clone());
            }
            Position::LevelWithFirst => self.level.get_or_insert_default().push(epic.clone()),
        }
        Ok(())
    }

    /// Takes `epic` out, and its place with it when nothing else is there. Returns whether the
    /// queue held it.
    pub fn remove(&mut self, epic: &TicketId) -> bool {
        let held = self.contains(epic);
        if let Some(level) = &mut self.level {
            level.retain(|member| member != epic);
        }
        for place in &mut self.places {
            place.retain(|member| member != epic);
        }
        self.places.retain(|place| !place.is_empty());
        held
    }

    /// Why the numbers cannot be used, if they cannot.
    pub fn validate(&self, name: &str) -> Result<(), String> {
        if name.trim().is_empty() {
            return Err("a queue needs a name".to_owned());
        }
        if !(1..=100).contains(&self.step) {
            return Err(format!("queue {name}: --step must be from 1 to 100"));
        }
        if self.floor == 0 || self.floor > self.top || self.top > MAX_WEIGHT {
            return Err(format!(
                "queue {name}: --floor must be at least 1 and at most --top, and --top at most \
                 {MAX_WEIGHT}"
            ));
        }
        Ok(())
    }

    /// The queue in one line of the fleet's change log.
    pub fn describe(&self) -> String {
        let mut places: Vec<String> = Vec::new();
        if let Some(level) = self.level.as_deref().filter(|level| !level.is_empty()) {
            let epics: Vec<&str> = level.iter().map(TicketId::as_str).collect();
            places.push(format!("{} (level with the first)", epics.join(" + ")));
        }
        places.extend(self.places.iter().map(|place| {
            let epics: Vec<&str> = place.iter().map(TicketId::as_str).collect();
            epics.join(" + ")
        }));
        format!(
            "top {}, step {}%, floor {}, epics: {}",
            self.top,
            self.step,
            self.floor,
            if places.is_empty() {
                "none".to_owned()
            } else {
                places.join(", ")
            }
        )
    }
}

/// A line of `ignite queue list`: an epic in a queue, and its place and weight, which are `None`
/// while it takes no place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueMember {
    pub queue: String,
    pub epic: TicketId,
    pub title: String,
    pub place: Option<u32>,
    /// The weight of its place, or the temporary one that replaces it.
    pub weight: Option<u32>,
    /// Why it takes no place (`closed`, `parked` or `not released`), or that its weight is
    /// temporary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> TicketId {
        TicketId::new(text).unwrap()
    }

    fn queue(places: &[&[&str]]) -> EpicQueue {
        EpicQueue {
            top: 8000,
            step: 75,
            floor: 4000,
            level: None,
            places: places
                .iter()
                .map(|place| place.iter().map(|epic| id(epic)).collect())
                .collect(),
        }
    }

    fn weights(queue: &EpicQueue, inactive: &[&str]) -> Vec<(String, u32, u32)> {
        queue
            .weights(|epic| !inactive.contains(&epic.as_str()))
            .into_iter()
            .map(|(epic, at)| (epic.to_string(), at.place, at.weight))
            .collect()
    }

    fn row(epic: &str, place: u32, weight: u32) -> (String, u32, u32) {
        (epic.to_owned(), place, weight)
    }

    #[test]
    fn each_place_weighs_a_step_less_than_the_one_before_and_never_below_the_floor() {
        let queue = queue(&[&["E1", "E2"], &["E3"], &["E4"], &["E5"]]);
        assert_eq!(
            weights(&queue, &[]),
            [
                row("E1", 1, 8000),
                row("E2", 1, 8000),
                row("E3", 2, 6000),
                row("E4", 3, 4500),
                row("E5", 4, 4000),
            ]
        );
        // One of two epics in a place closing leaves the other there. Both closing moves the
        // rest up.
        assert_eq!(weights(&queue, &["E1"])[1], row("E3", 2, 6000));
        assert_eq!(
            weights(&queue, &["E1", "E2", "E4"]),
            [row("E3", 1, 8000), row("E5", 2, 6000)]
        );
    }

    #[test]
    fn adding_moves_an_epic_and_removing_drops_its_empty_place() {
        let mut queue = queue(&[&["E1"], &["E2"]]);
        queue.add(&id("E3"), &Position::Before(id("E2"))).unwrap();
        queue.add(&id("E4"), &Position::Last).unwrap();
        assert_eq!(queue.describe().rsplit(": ").next(), Some("E1, E3, E2, E4"));
        queue.add(&id("E4"), &Position::Beside(id("E1"))).unwrap();
        assert_eq!(queue.places.len(), 3);
        assert!(queue.remove(&id("E3")));
        assert!(!queue.remove(&id("E3")));
        assert_eq!(queue.describe().rsplit(": ").next(), Some("E1 + E4, E2"));
        assert!(queue.add(&id("E5"), &Position::Before(id("E9"))).is_err());
        assert!(queue.add(&id("E1"), &Position::Beside(id("E1"))).is_err());
        assert_eq!(queue.places.len(), 2);
    }

    #[test]
    fn a_queue_needs_a_step_of_1_to_100_and_a_floor_under_its_top() {
        assert!(queue(&[]).validate("sets").is_ok());
        for (top, step, floor) in [(1, 0, 1), (1, 101, 1), (10, 75, 11), (10, 75, 0)] {
            let bad = EpicQueue {
                top,
                step,
                floor,
                level: None,
                places: Vec::new(),
            };
            assert!(bad.validate("sets").is_err());
        }
    }

    #[test]
    fn level_epics_stay_at_place_one_without_taking_a_place() {
        let mut queue = queue(&[&["E1"], &["E2"], &["E3"]]);
        queue.add(&id("L1"), &Position::LevelWithFirst).unwrap();
        queue.add(&id("L2"), &Position::LevelWithFirst).unwrap();
        assert_eq!(
            weights(&queue, &[]),
            [
                row("L1", 1, 8000),
                row("L2", 1, 8000),
                row("E1", 1, 8000),
                row("E2", 2, 6000),
                row("E3", 3, 4500),
            ]
        );
        // Closing the first ordinary epic moves E2 to place 1 beside the level epics.
        assert_eq!(
            weights(&queue, &["E1"]),
            [
                row("L1", 1, 8000),
                row("L2", 1, 8000),
                row("E2", 1, 8000),
                row("E3", 2, 6000),
            ]
        );
        // With no active ordinary epic, active level epics remain at place 1.
        assert_eq!(
            weights(&queue, &["E1", "E2", "E3", "L2"]),
            [row("L1", 1, 8000)]
        );
        // A closed or parked level epic takes no place and does not affect ordinary places.
        assert_eq!(
            weights(&queue, &["L1", "L2"]),
            [row("E1", 1, 8000), row("E2", 2, 6000), row("E3", 3, 4500)]
        );
        assert!(
            queue
                .add(&id("E4"), &Position::Before(id("L1")))
                .unwrap_err()
                .contains("no place in the order")
        );
        assert!(
            queue
                .add(&id("E4"), &Position::Beside(id("L2")))
                .unwrap_err()
                .contains("no place in the order")
        );
        // Moving an epic into and out of the level list updates members and describe.
        queue.add(&id("E2"), &Position::LevelWithFirst).unwrap();
        assert!(queue.is_level(&id("E2")));
        queue.add(&id("L1"), &Position::Before(id("E3"))).unwrap();
        assert!(!queue.is_level(&id("L1")));
        assert_eq!(
            queue.describe().rsplit(": ").next(),
            Some("L2 + E2 (level with the first), E1, L1, E3")
        );
        assert!(queue.remove(&id("L2")));
        assert!(queue.remove(&id("E2")));
        assert_eq!(queue.level, Some(Vec::new()));
    }
}
