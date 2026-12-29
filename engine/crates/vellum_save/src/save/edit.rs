//! A direct state edit as the choice log records it ([`EditEntry`]): objects are addressed by
//! owner, zone, deterministic zone index, and card name rather than runtime slot id, so a replay
//! finds the exact same object and reapplies the edit.

use serde::{Deserialize, Serialize};
use vellum_engine::edit::{Edit, EditError};
use vellum_engine::ids::{CardId, SlotId};
use vellum_engine::sorting;
use vellum_engine::zone::Place;
use vellum_engine::{GameTable, Large, Layout, Number, Seat, State, Zone, ZoneKey};

use crate::checkpoint::CounterName;

use super::ZoneName;

/// Where in a library a moved card is placed, as serialized in a replay file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LibraryPosition {
    Top,
    Bottom,
    UnderTop(u8),
}

impl From<Place> for LibraryPosition {
    fn from(place: Place) -> Self {
        match place {
            Place::Top => LibraryPosition::Top,
            Place::Bottom => LibraryPosition::Bottom,
            Place::UnderTop(n) => LibraryPosition::UnderTop(n),
        }
    }
}

impl From<LibraryPosition> for Place {
    fn from(position: LibraryPosition) -> Self {
        match position {
            LibraryPosition::Top => Place::Top,
            LibraryPosition::Bottom => Place::Bottom,
            LibraryPosition::UnderTop(n) => Place::UnderTop(n),
        }
    }
}

/// An object addressed by its place in the game rather than its runtime slot id, matching how
/// [`crate::checkpoint`] orders zones so a replay locates the same object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditObject {
    /// The object's owner seat, or `None` for an unowned card in a shared zone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<u8>,
    /// The zone the object currently occupies.
    pub zone: ZoneName,
    /// Its 0-based index in that zone's deterministic order:
    /// - `battlefield`: entry order (`State::battlefield`),
    /// - `library` and `graveyard`: top-first depth (`0` is the top card),
    /// - `hand`, `exile`, `command`, `merged`: sorted by `(card name, slot index)`,
    /// - `stack`: bottom-first position in `State::stack`.
    pub index: u16,
    /// The card's printed name, verified on replay.
    pub card: String,
}

impl EditObject {
    /// Addresses `slot` in `state` by its owner, zone, deterministic index, and card name.
    pub fn describe<L: Layout>(
        state: &State<L>,
        table: &GameTable,
        slot: L::Slot,
    ) -> Result<EditObject, EditError> {
        let obj = state.object(slot);
        let zone = obj.zone();
        if zone == Zone::Nowhere {
            return Err(EditError::NoSuchObject);
        }
        let owner = obj.owner();
        let card = state.definition_name(table, slot).to_owned();
        let index = match zone {
            Zone::Battlefield => state
                .battlefield()
                .iter()
                .position(|&s| s == slot)
                .ok_or(EditError::NoSuchObject)?,
            Zone::Library => {
                let list = state.library(owner.unwrap_or(Seat::P0));
                let pos = list
                    .iter()
                    .position(|&s| s == slot)
                    .ok_or(EditError::NoSuchObject)?;
                list.len() - 1 - pos
            }
            Zone::Graveyard => {
                let list = state.graveyard(owner.unwrap_or(Seat::P0));
                let pos = list
                    .iter()
                    .position(|&s| s == slot)
                    .ok_or(EditError::NoSuchObject)?;
                list.len() - 1 - pos
            }
            Zone::Stack => state
                .stack()
                .iter()
                .position(|e| e.spell().is_some_and(|r| r.slot == slot))
                .ok_or(EditError::NoSuchObject)?,
            Zone::Hand | Zone::Exile => {
                let seat = owner.ok_or(EditError::NoSuchObject)?;
                let slots = state
                    .zone(ZoneKey::Of(seat, zone))
                    .sorted(|s| (state.definition_name(table, s), s.index(), s));
                slots
                    .iter()
                    .position(|&(_, _, s)| s == slot)
                    .ok_or(EditError::NoSuchObject)?
            }
            Zone::Command | Zone::Merged | Zone::Outside | Zone::Ante => {
                let mut slots: Vec<L::Slot> = L::Slot::all()
                    .filter(|&s| {
                        let o = state.object(s);
                        o.zone() == zone && o.owner() == owner
                    })
                    .collect();
                sorting::by_key(&mut slots, |&s| {
                    (state.definition_name(table, s), s.index())
                });
                slots
                    .iter()
                    .position(|&s| s == slot)
                    .ok_or(EditError::NoSuchObject)?
            }
            Zone::Nowhere => return Err(EditError::NoSuchObject),
        };
        let index = u16::try_from(index).map_err(|_| EditError::Full)?;
        Ok(EditObject {
            owner: owner.map(Seat::get),
            zone: zone.into(),
            index,
            card,
        })
    }

    /// Resolves this address back to a live slot in `state`, checking owner and card name.
    pub fn resolve<L: Layout>(
        &self,
        state: &State<L>,
        table: &GameTable,
    ) -> Result<L::Slot, String> {
        let owner = self
            .owner
            .map(|seat| Seat::try_new(seat).ok_or_else(|| format!("no seat {seat}")))
            .transpose()?;
        let zone: Zone = self.zone.into();
        let index = usize::from(self.index);
        let slot = match zone {
            Zone::Battlefield => state.battlefield().get(index).copied(),
            Zone::Library => {
                let list = state.library(owner.unwrap_or(Seat::P0));
                list.len()
                    .checked_sub(1 + index)
                    .and_then(|pos| list.get(pos).copied())
            }
            Zone::Graveyard => {
                let list = state.graveyard(owner.unwrap_or(Seat::P0));
                list.len()
                    .checked_sub(1 + index)
                    .and_then(|pos| list.get(pos).copied())
            }
            Zone::Stack => state
                .stack()
                .get(index)
                .and_then(|e| e.spell().map(|r| r.slot)),
            Zone::Hand | Zone::Exile => {
                let seat = owner.ok_or_else(|| format!("{zone:?} requires an owner"))?;
                let slots = state
                    .zone(ZoneKey::Of(seat, zone))
                    .sorted(|s| (state.definition_name(table, s), s.index(), s));
                slots.get(index).map(|&(_, _, s)| s)
            }
            Zone::Command | Zone::Merged | Zone::Outside | Zone::Ante => {
                let mut slots: Vec<L::Slot> = L::Slot::all()
                    .filter(|&s| {
                        let o = state.object(s);
                        o.zone() == zone && o.owner() == owner
                    })
                    .collect();
                sorting::by_key(&mut slots, |&s| {
                    (state.definition_name(table, s), s.index())
                });
                slots.get(index).copied()
            }
            Zone::Nowhere => None,
        }
        .ok_or_else(|| {
            format!(
                "no object at {:?}[{}] ({})",
                self.zone, self.index, self.card
            )
        })?;

        let obj = state.object(slot);
        if obj.owner() != owner {
            return Err(format!(
                "object at {:?}[{}] has owner {:?}, expected {:?}",
                self.zone,
                self.index,
                obj.owner(),
                owner
            ));
        }
        let actual_name = state.definition_name(table, slot);
        if actual_name != self.card {
            return Err(format!(
                "object at {:?}[{}] is {:?}, expected {:?}",
                self.zone, self.index, actual_name, self.card
            ));
        }
        Ok(slot)
    }
}

/// The serialized form of one [`Edit`] action in a replay log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EditAction {
    Move {
        object: EditObject,
        zone: ZoneName,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        position: Option<LibraryPosition>,
    },
    RemoveStackEntry {
        index: usize,
    },
    SetLife {
        player: u8,
        life: i64,
    },
    SetCounters {
        object: EditObject,
        counter: CounterName,
        count: u64,
    },
    SetTapped {
        object: EditObject,
        tapped: bool,
    },
    SetController {
        object: EditObject,
        controller: u8,
    },
    Create {
        card: String,
        zone: ZoneName,
        owner: u8,
    },
    EndTurn,
}

/// One state edit recorded in the replay choice log (`Entry::Edit`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditEntry {
    /// Whether triggers and state-based actions ran after this edit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub with_rules: bool,
    /// The edit action to apply.
    pub action: EditAction,
}

impl EditEntry {
    /// Records `edit` against `state` before the edit is applied, addressing any referenced
    /// objects by their zone position and card name.
    pub fn describe<L: Layout>(
        state: &State<L>,
        table: &GameTable,
        edit: &Edit<L>,
        with_rules: bool,
    ) -> Result<EditEntry, EditError> {
        let action = match *edit {
            Edit::Move {
                object,
                zone,
                position,
            } => EditAction::Move {
                object: EditObject::describe(state, table, object)?,
                zone: zone.into(),
                position: position.map(LibraryPosition::from),
            },
            Edit::RemoveStackEntry { index } => EditAction::RemoveStackEntry { index },
            Edit::SetLife { player, life } => EditAction::SetLife {
                player: player.get(),
                life: life.to_layout::<i64>().expect("any life value fits in i64"),
            },
            Edit::SetCounters {
                object,
                kind,
                count,
            } => EditAction::SetCounters {
                object: EditObject::describe(state, table, object)?,
                counter: CounterName(kind),
                count: count
                    .to_layout::<u64>()
                    .expect("any counter count fits in u64"),
            },
            Edit::SetTapped { object, tapped } => EditAction::SetTapped {
                object: EditObject::describe(state, table, object)?,
                tapped,
            },
            Edit::SetController { object, controller } => EditAction::SetController {
                object: EditObject::describe(state, table, object)?,
                controller: controller.get(),
            },
            Edit::Create { card, zone, owner } => {
                if card.index() >= table.len() {
                    return Err(EditError::NoSuchCard);
                }
                EditAction::Create {
                    card: table.entry_name(card).to_owned(),
                    zone: zone.into(),
                    owner: owner.get(),
                }
            }
            Edit::EndTurn => EditAction::EndTurn,
        };
        Ok(EditEntry { with_rules, action })
    }

    /// Resolves this recorded edit into an [`Edit<Large>`] against `state`.
    pub fn resolve<L: Layout>(
        &self,
        state: &State<L>,
        table: &GameTable,
    ) -> Result<Edit<Large>, String> {
        let seat = |s: u8| Seat::try_new(s).ok_or_else(|| format!("no seat {s}"));
        let to_large = |slot: L::Slot| slot.to().expect("any slot fits in Large");
        Ok(match &self.action {
            EditAction::Move {
                object,
                zone,
                position,
            } => Edit::Move {
                object: to_large(object.resolve(state, table)?),
                zone: (*zone).into(),
                position: position.map(Place::from),
            },
            &EditAction::RemoveStackEntry { index } => Edit::RemoveStackEntry { index },
            &EditAction::SetLife { player, life } => Edit::SetLife {
                player: seat(player)?,
                life,
            },
            EditAction::SetCounters {
                object,
                counter,
                count,
            } => Edit::SetCounters {
                object: to_large(object.resolve(state, table)?),
                kind: counter.0,
                count: *count,
            },
            EditAction::SetTapped { object, tapped } => Edit::SetTapped {
                object: to_large(object.resolve(state, table)?),
                tapped: *tapped,
            },
            EditAction::SetController { object, controller } => Edit::SetController {
                object: to_large(object.resolve(state, table)?),
                controller: seat(*controller)?,
            },
            EditAction::Create { card, zone, owner } => {
                let card_ix = table
                    .index_named(card)
                    .ok_or_else(|| format!("no card named {card:?} in game table"))?;
                Edit::Create {
                    card: card_ix,
                    zone: (*zone).into(),
                    owner: seat(*owner)?,
                }
            }
            EditAction::EndTurn => Edit::EndTurn,
        })
    }
}
