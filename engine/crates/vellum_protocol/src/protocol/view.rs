//! The view types: what the UI draws of the game, relative to the viewer.

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use vellum_messages::Msg;

use crate::card_records::PrintingIx;

use super::{
    ActivatedEmblem, CardType, CommanderDamage, CompanionView, Counter, DecisionView, Declaration,
    DungeonView, GameEvent, Keyword, LossReason, ManaPool, NamedCounter, OutcomeView, PaidCost,
    PlayerDesignation, Players, ProposalView, Side, Step, StopsSetting, TargetRef, ZoneName,
};

mod ability_changes;
mod battle;
mod designations;
mod doors;
mod evidence;
mod exile;
mod object;
mod record;
mod station;

pub use ability_changes::{AbilityChange, MarkedAbility};
pub use designations::{DesignationView, LevelBar, PileSideView, SectorView};
pub use doors::{Door, DoorSide, DoorsView};
pub use evidence::EvidenceView;
pub use exile::{CastDuration, ExileCastKind, ExileStatus};
pub use object::{ObjectId, ObjectLabel, ObjectView};
pub use record::{AttackLimitView, ObjectRecord};
pub use station::{StationSymbol, StationView};

/// Everything the UI draws for one player at one moment: the game as they see it, where it
/// stands (their open decision, the opponent deciding, a step beginning, a stop or the end),
/// and what happened since the previous view. Players are named relative to the viewer.
///
/// A session emits a view as the game starts, as each step of the turn begins, before and so
/// after each of the opponent's decisions, at each of the viewer's, and at the end: every
/// event of the game is in exactly one view.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_view: Option<crate::match_play::MatchView>,
    pub status: Status,
    /// The other player answering a decision, relative to the viewer. During resolution this
    /// need not be the active player or the one who last held priority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_for: Option<Side>,
    /// Whose vote is being chosen, where a different player answers the question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vote_for: Option<Side>,
    /// Public scope of the opponent's card handling while their decision is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handling: Option<CardHandling>,
    /// Public attackers whose destination is still being chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_attackers: Option<Vec<ObjectId>>,
    pub turn: TurnView,
    /// Day or night (CR 732.1), once a card has made it either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_night: Option<super::DayNight>,
    pub players: Players,
    /// What the selected client providers contributed for this viewer. Recomputed locally.
    #[serde(skip)]
    pub places: Option<Arc<super::TablePlaces>>,
    /// The library and graveyard both players share, in a shared-deck game; none otherwise.
    /// In a shared game both players' [`PlayerState::library`] and [`PlayerState::graveyard`]
    /// are empty, every object whose `zone` is `Library` or `Graveyard` is in these piles, and
    /// a client never reads such an object's `owner` or `zone_side`. Exile stays as it is: the
    /// client draws one exile pile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<SharedPiles>,
    /// Permanents, in the order they entered.
    pub battlefield: Vec<ObjectId>,
    /// Every object in a zone, by slot: the battlefield, the stack, and each player's library,
    /// hand, graveyard, exile and sideboard.
    pub objects: Vec<ObjectView>,
    /// Bottom first.
    pub stack: Vec<StackItem>,
    /// What still waits for damage from a chosen source.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage_effects: Vec<WaitingDamage>,
    /// The viewer's priority stops.
    pub stops: StopsSetting,
    /// What happened since the previous view, oldest first, for animation.
    pub events: Vec<GameEvent>,
    /// The viewer's latest answer was taken back (`undo`): what happened since the decision
    /// asked again never did.
    pub undone: bool,
    /// The cards whose owner the finished game changed, by the slot each is in: empty while
    /// the game goes on, and in a game not played for ante.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlement: Vec<super::TransferView>,
    /// What the viewer's screen does between the view before and this one
    /// ([`crate::script`]): every view a game in progress sends has one. A view built on its
    /// own, and one recorded before scripts were, has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<crate::script::Script>,
}

/// One inspector line shared by the source and the protected player or permanent.
/// A source that has left play may no longer have a public card.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WaitingDamage {
    pub source: Option<ObjectId>,
    pub protected: Option<TargetRef>,
    pub line: Msg,
}

impl PlayerView {
    /// The stack in display order, with the entry whose resolution is waiting for a decision
    /// at the top. Callers can omit spells whose cards have already moved to another zone.
    pub fn stack_with_resolving(&self) -> impl DoubleEndedIterator<Item = &StackItem> {
        let resolving = match &self.status {
            Status::Deciding { decision } => decision.resolving.as_ref(),
            _ => None,
        };
        self.stack.iter().chain(resolving)
    }

    /// Cards in a player's or the shared library or graveyard, in pile order.
    pub fn ordered_pile(&self, side: Option<Side>, zone: ZoneName) -> &[ObjectId] {
        let player = side.map(|side| self.players.at(side));
        match (player, zone) {
            (Some(player), ZoneName::Library) => &player.library,
            (Some(player), ZoneName::Graveyard) => &player.graveyard,
            (None, ZoneName::Library) => self.shared.as_ref().map_or(&[], |shared| &shared.library),
            (None, ZoneName::Graveyard) => {
                self.shared.as_ref().map_or(&[], |shared| &shared.graveyard)
            }
            _ => &[],
        }
    }

    /// The printing that the source object of `item`, an ability, shows in this view
    /// (`ObjectView::printing`), so that the ability is drawn with the same picture as the card
    /// it came from. `None` for a spell, for an ability with no source, for a source this view
    /// no longer holds, and for a source that shows its card's ordinary printing.
    #[must_use]
    pub fn ability_printing(&self, item: &StackItem) -> Option<PrintingIx> {
        let StackItem::Ability {
            source: Some(source),
            ..
        } = item
        else {
            return None;
        };
        let object = self.objects.iter().find(|object| object.slot == *source)?;
        object.printing
    }
}

/// Where the game stands for the viewer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Status {
    /// The viewer must decide; the game waits for their answer.
    Deciding {
        decision: DecisionView,
    },
    /// An AI is deciding. The client can time its search.
    Thinking,
    /// Another human is deciding. Their answer can take as long as they need.
    WaitingForHuman,
    /// A board with no game behind it: no one decides and no further view is on its way. The
    /// graphics probe's board and the boards that tests and stories build show it.
    Idle,
    /// A step of the turn began, and the game goes on through it without the viewer: the next
    /// view follows at once.
    Playing,
    /// The session stopped while the agent was deciding (it was replaced or closed): no
    /// decision opens again.
    Stopped,
    /// Another player proposed a shortcut, and the viewer is asked to accept it or name the
    /// iteration where they will choose differently ([`crate::protocol::ShortcutResponse`]).
    Proposed {
        proposal: ProposalView,
    },
    /// The viewer proposed a shortcut, and the other players are answering it.
    AwaitingResponses {
        proposal: ProposalView,
    },
    Over {
        outcome: OutcomeView,
    },
}

/// The `owner` and `controller` of every object in a shared library or graveyard
/// ([`PlayerView::shared`]), in every seat's view. No player owns such a card, and a client
/// never reads either field for one; the session names one fixed side so that a seat's
/// script can say what its view says.
pub const SHARED_PILE_SIDE: Side = Side::YOU;

/// The library and graveyard that both players share in a shared-deck game
/// ([`PlayerView::shared`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedPiles {
    /// Bottom first.
    pub library: Vec<ObjectId>,
    /// Bottom first.
    pub graveyard: Vec<ObjectId>,
}

/// Which part of the table the opponent is handling. The scope names a zone and how
/// much of it is in use, without the candidates, their identities or any picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "zone", rename_all = "camelCase")]
pub enum CardHandling {
    /// The top `count` cards, or the whole library during a search. In a shared game `side` is
    /// the player who looks, and the library is the shared one ([`PlayerView::shared`]).
    Library {
        side: Side,
        count: Option<u16>,
        /// Whether a scry or surveil lifts the counted cards beside the library.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scry: Option<bool>,
    },
    Hand {
        side: Side,
    },
}

/// Face up or face down
/// ([CR 110.5](https://yawgatog.com/resources/magic-rules/#R1105)): one of a permanent's
/// statuses. Cards elsewhere are face up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Facing {
    Up,
    Down,
}

/// A game session, numbered from 1 in the order sessions start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SessionId(pub u32);

/// Names one decision of the human's in one session. The UI echoes the one it received to
/// answer it, and never looks inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionId {
    pub session: SessionId,
    /// Numbers the session's decisions of the human's from 1.
    pub seq: u32,
}

/// A candidate of a decision, by its position in [`DecisionView::candidates`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateIndex(pub u16);

/// The count of the active player's own turns, the current one included, when the game's
/// `number`th turn is under way. The two sides take turns in strict alternation
/// ([CR 103.8](https://yawgatog.com/resources/magic-rules/#R1038): "The starting player takes
/// their first turn."), so turns 1 and 2 are each side's first, turns 3 and 4 their second.
#[must_use]
pub const fn own_number(number: u16) -> u16 {
    number.div_ceil(2)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnView {
    /// The game's turns so far, both players' together: 0 before the first turn. Orders turns.
    pub number: u16,
    /// The active player's own turn count, which is what players call "turn N": the starting
    /// player's first turn and the other player's first turn are both 1. See [`own_number`].
    pub own_number: u16,
    pub active: Side,
    pub step: Step,
    /// The side with engine priority, if the game uses priority.
    pub priority: Option<Side>,
    /// Who takes the first turn (CR 103.1); none while the coin flip's winner chooses.
    pub starting: Option<Side>,
    /// Who won the coin flip that chose who chooses, in a game begun by one: the session's to
    /// say ([`crate::Game`]), as the position no longer holds it.
    pub flip_winner: Option<Side>,
    /// The side controlling the active player this turn, when another player does
    /// ([CR 724.1]): that side makes the active player's decisions, so a view whose
    /// `controlled_by` is [`Side::YOU`] and whose `active` is [`Side::OPPONENT`] acts for the
    /// opponent.
    ///
    /// [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controlled_by: Option<Side>,
    /// The side whose turn begins after this one, which an extra turn that is waiting changes
    /// from the other side ([CR 500.7]: "The most recently created turn will be taken
    /// first."). None in a view without a game behind it, and in views saved before this
    /// field; the turns are then taken to alternate.
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_active: Option<Side>,
}

/// One player's public state and their ordered zones. Their hand and exile are the objects
/// they own in those zones.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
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
    /// The combat damage each commander has dealt this player over the game.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commander_damage: Vec<CommanderDamage>,
}

/// How far a permanent is from satisfying a counted condition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionProgress {
    pub label: Msg,
    pub count: u32,
    pub of: u8,
    pub description: Msg,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<Msg>,
}

impl ConditionProgress {
    /// The line the inspector shows, given the formatted `label`: "Rooms 2/7".
    #[must_use]
    pub fn heading(&self, label: &str) -> String {
        format!("{label} {}/{}", self.count, self.of)
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerToughness {
    pub power: i64,
    pub toughness: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterView {
    pub kind: Counter,
    pub count: i64,
}

/// A creature's part in combat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Combat {
    /// Attacking a player or the named planeswalker or battle, or still in combat after the
    /// target left.
    #[serde(rename_all = "camelCase")]
    Attacking {
        /// The planeswalker or battle it attacks, if it attacks a permanent.
        planeswalker: Option<ObjectId>,
        /// The player it attacks, in a game that began with more than two players. None at a
        /// table of two, where the player it attacks is always its controller's opponent, and
        /// none when it attacks a planeswalker or battle.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<Side>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target_departed: Option<bool>,
        blocked: bool,
    },
    /// The blocker faces the first attacker and has a line to each attacker it blocks.
    #[serde(rename_all = "camelCase")]
    Blocking {
        attacker: Option<ObjectId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<ObjectId>,
    },
}

/// A spell or ability on the stack.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StackItem {
    /// The spell in `slot`, whose object says what it is and who controls it.
    Spell {
        slot: ObjectId,
        targets: Vec<TargetRef>,
        /// The announced value of X.
        x: u64,
        /// The alternative and additional costs it was cast with, in its card's order: what
        /// they change, as an overload cost turns each "target" into "each", its printed text
        /// does not say.
        paid: Vec<PaidCost>,
        /// A waterbend cost was paid, or is being paid, to cast it.
        #[serde(default, rename = "tapsToPay", skip_serializing_if = "Option::is_none")]
        taps_to_pay: Option<bool>,
        /// Number of identical Storm copies or batched spells represented by this entry.
        #[serde(default = "super::one_u64", skip_serializing_if = "super::is_one_u64")]
        count: u64,
    },
    /// An ability from `source`, which may have left its zone since. An emblem has no source
    /// object. The stack shows the face named `name`. For a granted ability this can be the
    /// recipient's face, while `ability` indexes the granting face's grants and `text` supplies
    /// the words missing from the recipient's printed text.
    Ability {
        source: Option<ObjectId>,
        ability: u8,
        granted: bool,
        name: String,
        /// A triggered ability rather than an activated one.
        triggered: bool,
        /// Its cost lets permanents be tapped in place of mana, each a pick of its
        /// controller's: the taps are seen before the ability is.
        #[serde(default, rename = "tapsToPay", skip_serializing_if = "Option::is_none")]
        taps_to_pay: Option<bool>,
        /// The chapter number that triggered this ability, including when several
        /// chapters share one paragraph.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapter: Option<u8>,
        /// The final chapter number of the Saga whose chapter this ability is, read from the
        /// definition that triggered, so a Saga that has left the battlefield still says it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chapters: Option<u8>,
        /// The power required by a crew ability, including abilities a permanent gained.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        crew: Option<u8>,
        /// A permanent the triggering event names, such as the Vehicle a creature crewed.
        #[serde(
            default,
            rename = "relatedObject",
            skip_serializing_if = "Option::is_none"
        )]
        related_object: Option<ObjectId>,
        /// The door that has the ability, where its source is a Room.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        door: Option<DoorSide>,
        /// The ability is cycling or typecycling.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        cycling: bool,
        /// The ability is firebending, whose mana leaves its source as fire.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        firebending: bool,
        /// The ability is station ([CR 702.184a]). Its source stands in a field of light until
        /// the ability leaves the stack.
        ///
        /// [CR 702.184a]: https://yawgatog.com/resources/magic-rules/#R702184a
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        station: bool,
        /// The speed this ability raises its controller's to, where it is the inherent ability
        /// of a player with speed, which has no source ([CR 702.179d]).
        ///
        /// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
        #[serde(default, skip_serializing_if = "Option::is_none")]
        speed: Option<u8>,
        /// How many paragraphs of its face's text say abilities of its kind (triggered, or
        /// activated) before the one that says it, so the UI finds its paragraph.
        nth: u8,
        /// Its rules text as its definition says it, when the printed text of its face has no
        /// paragraph that says it: an ability another object grants, or one past the printed
        /// paragraphs of its kind, as a token's or an emblem's with no text in the card store
        /// is. None where the UI finds the `nth` paragraph.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        /// The title of its plate, where that is not the name of its source.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        controller: Side,
        targets: Vec<TargetRef>,
        /// The announced value of X.
        x: u64,
        /// Number of identical batched triggers represented by this entry.
        #[serde(default = "super::one_u64", skip_serializing_if = "super::is_one_u64")]
        count: u64,
    },
}

impl StackItem {
    /// How many identical spells or triggers this stack entry represents.
    #[must_use]
    pub const fn count(&self) -> u64 {
        match *self {
            Self::Spell { count, .. } | Self::Ability { count, .. } => count,
        }
    }
}

/// Whether a count is zero, which a view leaves out.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
const fn is_zero(n: &u8) -> bool {
    *n == 0
}
