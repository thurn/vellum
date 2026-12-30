//! What the player view says of each player beyond their life and zones: their mana, a
//! dungeon, a revealed companion and the rule effects shown on them.

use serde::{Deserialize, Serialize};

use super::ObjectId;

/// Mana by type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManaPool {
    pub white: u64,
    pub blue: u64,
    pub black: u64,
    pub red: u64,
    pub green: u64,
    pub colorless: u64,
    /// Some of this mana won't be lost as the step ends: firebending's, which stays until end of
    /// combat, or mana that a rule keeps or turns into another color instead ("you don't lose
    /// unspent red mana"). The client marks the pool so the player sees it stays.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept: bool,
    /// How much of this mana came from snow sources, which alone pays {S}: 0 in a game where no card
    /// asks what made the mana. It is counted among the six types too.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub snow: u32,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A dungeon a player has in the command zone (CR 309.2b): its rooms and the one their
/// venture marker is on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DungeonView {
    /// The dungeon card's name.
    pub name: String,
    /// The rooms' names, topmost first.
    pub rooms: Vec<String>,
    /// The room the venture marker is on, by its place in `rooms`.
    pub room: u8,
}

/// An emblem of a player with an activated ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivatedEmblem {
    /// Its place among the player's emblems ([`super::PlayerState::emblems`]).
    pub place: u8,
    /// The object that a candidate which activates its ability names.
    pub slot: ObjectId,
}

/// Public information about a player's revealed companion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanionView {
    pub name: String,
    /// The current priority decision offers the special action to this player.
    pub can_pay: bool,
}

/// A public rule effect shown on a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayerDesignation {
    ProtectionFromEverything,
    /// The player is the monarch.
    Monarch,
    /// The player has the initiative.
    Initiative,
    /// The player has the city’s blessing.
    CitysBlessing,
    /// The player has an enduring story.
    EnduringStory,
    /// A rule change says the player can't gain life.
    CantGainLife,
    /// The player has protection from each of their opponents.
    ProtectionFromOpponents,
    /// A rule change lets this player choose how each player votes.
    ChoosesVotes,
}

impl PlayerDesignation {
    /// The title displayed when inspecting this effect.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::ProtectionFromEverything => "Protection from Everything",
            Self::Monarch => "The Monarch",
            Self::Initiative => "The Initiative",
            Self::CitysBlessing => "The City's Blessing",
            Self::EnduringStory => "Enduring Story",
            Self::CantGainLife => "Can't gain life",
            Self::ProtectionFromOpponents => "Protection from Opponents",
            Self::ChoosesVotes => "Chooses votes",
        }
    }

    /// Whether the effect is a protection, which the player's life shows with a crest.
    #[must_use]
    pub const fn protects(self) -> bool {
        self.protection_reminder().is_some()
    }

    /// What a protection keeps from the player, for the inspector, or `None` for an effect that
    /// is no protection.
    #[must_use]
    pub const fn protection_reminder(self) -> Option<&'static str> {
        match self {
            // Arena's reminder text at uzg_P976qhc 42:19.5.
            Self::ProtectionFromEverything => Some(
                "A player with protection from everything can't be targeted, dealt damage, or \
                 enchanted.",
            ),
            // The reminder text Absolute Virtue prints, said of any player.
            Self::ProtectionFromOpponents => Some(
                "A player with protection from their opponents can't be targeted, dealt damage, \
                 or enchanted by anything their opponents control.",
            ),
            Self::Monarch
            | Self::Initiative
            | Self::CitysBlessing
            | Self::EnduringStory
            | Self::CantGainLife
            | Self::ChoosesVotes => None,
        }
    }
}

/// Whether it is day or night (CR 732.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DayNight {
    Day,
    Night,
}
