//! What a view says of one player.

use serde::{Deserialize, Serialize};

use super::{ObjectId, is_zero};
use crate::protocol::{
    ActivatedEmblem, CommanderDamage, CompanionView, Declaration, DungeonView, LossReason,
    ManaPool, NamedCounter, PlayerDesignation,
};
#[cfg(doc)]
use crate::protocol::{PlayerView, ZoneName};

/// One player's public state and their ordered zones. Their hand and exile are the objects
/// they own in those zones.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    /// The player's team, counted from 0 by each team's first seat, the same to every viewer.
    /// None in a game without teams.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<u8>,
    pub life: i64,
    /// Unspent mana.
    pub mana: ManaPool,
    pub lands_played: u8,
    /// How many more lands they may play this turn (see CR 305.2a): the format's one and any
    /// extra land plays in force for them, less those they have played. Left out when none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub land_plays_left: u8,
    pub mulligans: u8,
    /// Where they are in the mulligan (CR 103.5): kept, once the game begins.
    pub mulligan: Declaration,
    /// Bottom first. Empty in a shared-deck game, whose library is [`PlayerView::shared`]'s.
    pub library: Vec<ObjectId>,
    /// Bottom first. Empty in a shared-deck game, whose graveyard is [`PlayerView::shared`]'s.
    pub graveyard: Vec<ObjectId>,
    /// The emblems' names.
    pub emblems: Vec<String>,
    /// The emblems with an activated ability, by the place of their names among `emblems`, so
    /// that a candidate that activates one is found from its name. An emblem is no object the
    /// view shows. Left out when there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activated_emblems: Vec<ActivatedEmblem>,
    /// How many times the Ring has tempted the player, 0 to 4 (CR 701.54c).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ring_level: u8,
    /// The player's speed (CR 702.179): 0 for none, else 1 to 4.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub speed: u8,
    /// Public counters on the player, named by the rules.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_counters: Vec<NamedCounter<i64>>,
    /// Public rule effects currently in force for this player.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub designations: Vec<PlayerDesignation>,
    /// The revealed companion while it is still outside the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companion: Option<CompanionView>,
    /// The dungeon the player has in the command zone, and where their venture marker is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dungeon: Option<DungeonView>,
    /// How many dungeons the player has completed (CR 309.7), kept once `dungeon` is gone.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub completed_dungeons: u8,
    /// The names of the dungeons the player has completed, each once, in the game's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub completed_dungeon_names: Vec<String>,
    /// Why the player left the game, once they have (see [CR 800.4a]): "When a player leaves
    /// the game, all objects ... owned by that player leave the game". In a game of more than
    /// two the game goes on without them, and they keep their side.
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<LossReason>,
    /// How many cards are in the player's hand. A client can count the viewer's own from the
    /// objects; this says it for every seat.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub hand_count: u8,
    /// The player's cards in the command zone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<ObjectId>,
    /// The commander tax of each card of `command`, in step with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commander_tax: Vec<u8>,
    /// How many cards are left in the player's Attraction deck. Nobody sees which they are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub attraction_deck: u8,
    /// The player's face-up pile of Attractions that left play ([`ZoneName::Junkyard`]), the
    /// latest last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub junkyard: Vec<ObjectId>,
    /// The numbers of the sticker sheets the player has for the game, which everyone sees (CR
    /// 103.2d), in the order a sticker names them by.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sticker_sheets: Vec<u8>,
    /// The combat damage each commander has dealt this player over the game.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commander_damage: Vec<CommanderDamage>,
}
