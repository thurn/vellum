//! The players of a view: each seated player's public state, by side.

use serde::{Deserialize, Serialize};

use vellum_messages::Msg;

use super::{ObjectId, ObjectLabel, PlayerState, PlayerView, Side, Status};

/// A plate beside a seat. The client chooses its layout and visual treatment.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SeatBadge {
    /// Stable across views and unique among the module's badges for this seat.
    pub key: String,
    /// A card in the projection whose face the client may show on the plate.
    pub card: Option<ObjectId>,
    pub text: Msg,
    pub tip: Msg,
    pub warning: bool,
    pub placement: BadgePlacement,
}

/// Which shared layout draws a seat contribution.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgePlacement {
    #[default]
    Both,
    Plate {
        fallback: Msg,
        name: Msg,
    },
    Pager {
        name: Msg,
    },
}

/// Data for the shared table layout, in provider order. Badge keys are scoped to
/// the contributing module and seat. Only a visible card can supply a picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TablePlaces {
    pub badges: Vec<(Side, SeatBadge)>,
    pub labels: Vec<ObjectLabel>,
}

impl PlayerView {
    pub fn seat_badges(&self, side: Side) -> impl Iterator<Item = &SeatBadge> {
        self.places
            .iter()
            .flat_map(|places| &places.badges)
            .filter_map(move |(seat, badge)| (*seat == side).then_some(badge))
    }

    #[must_use]
    pub fn badge_face(&self, badge: &SeatBadge) -> Option<&str> {
        let slot = badge.card?;
        self.objects
            .iter()
            .find(|object| object.slot == slot)?
            .printed_name()
    }
}

impl PlayerView {
    /// Whose decision to highlight. Older duel recordings identify the opponent by status alone.
    #[must_use]
    pub fn deciding_side(&self) -> Option<Side> {
        match self.status {
            Status::Deciding { .. } => Some(Side::YOU),
            Status::Thinking | Status::WaitingForHuman => self
                .waiting_for
                .or_else(|| (self.players.seats.len() == 2).then_some(Side::OPPONENT)),
            _ => None,
        }
    }
}

/// Every seated player's public state, indexed by [`Side`]: the viewer first, then each
/// other player clockwise around the table from them, which is the default turn order. A reversed
/// turn order moves nobody. A player who left the game keeps their place, with
/// [`PlayerState::left`] set.
///
/// A game of two is written as `{"you": .., "opponent": ..}`, as it always was, so every
/// recording and fixture saved before games seated more still reads; a game of more is
/// written as `{"seats": [..]}`. Either reads back.
#[derive(Clone, Debug, PartialEq)]
pub struct Players {
    pub seats: Vec<PlayerState>,
}

impl Players {
    /// The players of a game of two.
    #[must_use]
    pub fn two(you: PlayerState, opponent: PlayerState) -> Players {
        Players {
            seats: vec![you, opponent],
        }
    }

    /// The public state for a seat relative to the viewer.
    ///
    /// # Panics
    ///
    /// If the game seats nobody at `side`.
    #[must_use]
    pub fn at(&self, side: Side) -> &PlayerState {
        &self.seats[side.index()]
    }

    /// [`Players::at`], to change.
    pub fn at_mut(&mut self, side: Side) -> &mut PlayerState {
        &mut self.seats[side.index()]
    }

    /// The viewer's own state.
    #[must_use]
    pub fn you(&self) -> &PlayerState {
        self.at(Side::YOU)
    }

    /// [`Players::you`], to change.
    pub fn you_mut(&mut self) -> &mut PlayerState {
        self.at_mut(Side::YOU)
    }

    /// Each seated player with their side, the viewer first, then clockwise.
    pub fn sides(&self) -> impl Iterator<Item = (Side, &PlayerState)> {
        self.seats
            .iter()
            .enumerate()
            .map(|(i, p)| (Side::new(u8::try_from(i).expect("a seat fits in u8")), p))
    }

    /// The viewer's opponents (their [`enemies`](Players::enemies)) with their sides, clockwise
    /// from the viewer.
    pub fn opponents(&self) -> impl Iterator<Item = (Side, &PlayerState)> {
        self.enemies(Side::YOU)
    }

    /// Everyone else at the table, teammates included, clockwise from the viewer.
    pub fn others(&self) -> impl Iterator<Item = (Side, &PlayerState)> {
        self.sides().skip(1)
    }

    /// Whether `a` and `b` are one player or on one team.
    #[must_use]
    pub fn are_allies(&self, a: Side, b: Side) -> bool {
        a == b || (self.at(a).team.is_some() && self.at(a).team == self.at(b).team)
    }

    /// The other players on the team of `side`, those who left the game included. None in a game
    /// without teams.
    pub fn teammates(&self, side: Side) -> impl Iterator<Item = (Side, &PlayerState)> {
        self.sides()
            .filter(move |&(other, _)| other != side && self.are_allies(side, other))
    }

    /// The players who are not on the team of `side`, those who left the game included.
    pub fn enemies(&self, side: Side) -> impl Iterator<Item = (Side, &PlayerState)> {
        self.sides()
            .filter(move |&(other, _)| !self.are_allies(side, other))
    }
}

impl Serialize for Players {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct as _;
        if let [you, opponent] = self.seats.as_slice() {
            let mut out = serializer.serialize_struct("Players", 2)?;
            out.serialize_field("you", you)?;
            out.serialize_field("opponent", opponent)?;
            out.end()
        } else {
            let mut out = serializer.serialize_struct("Players", 1)?;
            out.serialize_field("seats", &self.seats)?;
            out.end()
        }
    }
}

impl<'de> Deserialize<'de> for Players {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Players, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Written {
            seats: Option<Vec<PlayerState>>,
            you: Option<PlayerState>,
            opponent: Option<PlayerState>,
        }
        match Written::deserialize(deserializer)? {
            Written {
                seats: Some(seats),
                you: None,
                opponent: None,
            } => Ok(Players { seats }),
            Written {
                seats: None,
                you: Some(you),
                opponent: Some(opponent),
            } => Ok(Players::two(you, opponent)),
            _ => Err(serde::de::Error::custom(
                "players are either `seats`, or `you` and `opponent`",
            )),
        }
    }
}

/// The combat damage one commander has dealt a player over the course of the game (see
/// [CR 903.10a]): "A player who’s been dealt 21 or more combat damage by the same commander
/// over the course of the game loses the game."
///
/// [CR 903.10a]: https://yawgatog.com/resources/magic-rules/#R90310a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommanderDamage {
    pub from: ObjectId,
    pub amount: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn players(seats: usize) -> Players {
        let states = (0..seats).map(|life| PlayerState::neutral(i64::try_from(life).unwrap()));
        Players {
            seats: states.collect(),
        }
    }

    /// A game of two is written as every view of one was before games seated more, and a game
    /// of more by its list of seats. Each reads back as written.
    #[test]
    fn players_are_written_by_side_and_read_back() {
        let two = serde_json::to_value(players(2)).unwrap();
        assert_eq!(two["you"]["life"], 0);
        assert_eq!(two["opponent"]["life"], 1);
        let four = serde_json::to_value(players(4)).unwrap();
        assert_eq!(four["seats"][3]["life"], 3);
        for written in [two, four] {
            let read: Players = serde_json::from_value(written.clone()).unwrap();
            assert_eq!(serde_json::to_value(read).unwrap(), written);
        }
    }
}
