//! The view types: what the UI draws of the game, relative to the viewer.

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use vellum_messages::Msg;

use crate::card_records::PrintingIx;

use super::{
    CardType, Counter, DecisionView, GameEvent, Keyword, NamedCounter, OutcomeView, Players,
    ProposalView, Side, Step, StopsSetting, TargetRef, ZoneName,
};

mod ability_changes;
mod battle;
mod designations;
mod doors;
mod evidence;
mod exile;
mod object;
mod party;
mod player;
mod stack;
mod station;

pub use ability_changes::{AbilityChange, MarkedAbility};
pub use designations::{AttractionView, DesignationView, LevelBar, PileSideView, SectorView};
pub use doors::{Door, DoorSide, DoorsView};
pub use evidence::EvidenceView;
pub use exile::{CastDuration, ExileCastKind, ExileStatus};
pub use object::{ObjectId, ObjectLabel, ObjectView};
pub use party::PartyView;
pub use player::PlayerState;
pub use stack::StackItem;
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
    /// What all players have paid so far, while another player decides how much mana they add to a
    /// payment that every player may join.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined_total: Option<u16>,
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
    /// Whether it is the turn of `side`: theirs alone, or their team's where teams share turns.
    #[must_use]
    pub fn is_active(&self, side: Side) -> bool {
        self.takes_turn_with(side, self.turn.active)
    }

    /// Whether `a` and `b` take their turns together.
    #[must_use]
    pub fn takes_turn_with(&self, a: Side, b: Side) -> bool {
        a == b || (self.turn.shared && self.players.are_allies(a, b))
    }

    /// The stack in display order, bottom first, with the entry whose resolution is waiting
    /// for a decision where it was: at the top, unless spells have been cast above it since.
    /// Callers can omit spells whose cards have already moved to another zone.
    pub fn stack_with_resolving(&self) -> impl DoubleEndedIterator<Item = &StackItem> {
        let at = self.resolving_index().unwrap_or(self.stack.len());
        let (under, over) = self.stack.split_at(at);
        under.iter().chain(self.resolving()).chain(over)
    }

    /// The position in [`Self::stack_with_resolving`] of the entry whose resolution is waiting
    /// for the viewer's decision.
    pub fn resolving_index(&self) -> Option<usize> {
        let Status::Deciding { decision } = &self.status else {
            return None;
        };
        decision.resolving.as_ref()?;
        let above = usize::try_from(decision.resolving_above).unwrap_or(usize::MAX);
        Some(self.stack.len().saturating_sub(above))
    }

    fn resolving(&self) -> Option<&StackItem> {
        match &self.status {
            Status::Deciding { decision } => decision.resolving.as_ref(),
            _ => None,
        }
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
    /// Whether teams take their turns together ([CR 805.4]), so the turn is that of the whole
    /// team of [`TurnView::active`], its primary player. Ask [`PlayerView::is_active`].
    ///
    /// [CR 805.4]: https://yawgatog.com/resources/magic-rules/#R8054
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared: bool,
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

/// Limits on whom a creature may attack, such as Mystic Barrier's, which lets each player attack
/// only the nearest opponent in one direction (see CR 508.1c).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttackLimitView {
    /// The permanents whose abilities set the limits.
    pub by: Vec<ObjectId>,
    /// Whether they leave the creature no opponent it may attack.
    pub everyone: bool,
}

/// The mana that a land makes now ([`ObjectRecord::makes_mana`]).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MadeMana {
    /// The symbols of the types it makes, as "{W}{U}".
    pub symbols: String,
    /// Its mana ability as it works now, as "{T}: Add {W} or {U}."
    pub ability: String,
}

/// What a view says of one object ([`ObjectView`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag describes independent object state"
)]
pub struct ObjectRecord {
    pub slot: ObjectId,
    pub zone: ZoneName,
    /// Who owns the card. In a shared-deck game a client never reads it for an object in the
    /// shared library or graveyard ([`PlayerView::shared`]), where it is [`SHARED_PILE_SIDE`],
    /// as `controller` is.
    pub owner: Side,
    pub controller: Side,
    /// The name of the face up, which keys its record in the card store
    /// ([`crate::card_records`]); none for a card the viewer has not seen. A face-down
    /// permanent's controller may look at it (CR 708.5): its card's name, for them.
    pub name: Option<String>,
    /// Which printing of the card's name this slot shows, an index into the printing records of
    /// `vellum_card_records`; none is the card's ordinary printing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printing: Option<PrintingIx>,
    /// The other face of a known multi-face card, when one of its faces is up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_face: Option<String>,
    /// On the battlefield: this permanent is showing the back face of a transforming
    /// double-faced card ([CR 712.1](https://yawgatog.com/resources/magic-rules/#R7121)).
    /// When true, `other_face` names the front face it transformed from.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transformed: bool,
    /// On the battlefield: the doors of a Room. `name` is then its unlocked half's, both names,
    /// or none while both doors are locked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doors: Option<DoorsView>,
    /// Whether a permanent is face up or face down, part of its status (CR 110.5). A face-down
    /// one is a 2/2 creature with no name or text, whatever its card, unless the effect that put
    /// it onto the battlefield says otherwise (CR 708.2a).
    pub facing: Facing,
    pub token: bool,
    /// Number of identical tokens represented by this stack slot (1 for ordinary objects).
    #[serde(default = "super::one_u64", skip_serializing_if = "super::is_one_u64")]
    pub count: u64,
    pub tapped: bool,
    /// Can't attack or use its tap abilities yet (CR 302.6), if it is a creature.
    pub summoning_sick: bool,
    pub damage: i64,
    pub counters: Vec<CounterView>,
    /// On the battlefield, the Saga's final chapter number. Its current lore is in
    /// `counters`, and is zero while there is no lore counter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saga_chapters: Option<u8>,
    /// On the battlefield, a face-up Class's level bars in level order. A bar is an activated
    /// ability ([CR 717.2a]): "[Cost]: This Class’s level becomes N. Activate only if this
    /// Class is level N-1 and only as a sorcery". Paragraphs from a bar to the next say what
    /// that level gives; those before the first bar are level 1's. The last bar is the top level.
    ///
    /// [CR 717.2a]: https://yawgatog.com/resources/magic-rules/#R7172a
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub class_bars: Vec<LevelBar>,
    /// On the battlefield: the card types after continuous effects.
    pub types: Vec<CardType>,
    /// On the battlefield: the permanent was cast for its impending cost and is still
    /// counting down as a noncreature.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub impending: bool,
    /// Power and toughness of a creature permanent after continuous effects. For a visible
    /// creature card elsewhere, the values an ability of that card sets there.
    pub pt: Option<PowerToughness>,
    /// A copy effect can set the numbers that take the place of the printed power and
    /// toughness. The plaque compares `pt` with those numbers before counters and other effects.
    /// For a face-down permanent, the numbers it has instead of 2/2, if it has others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_pt: Option<[i8; 2]>,
    /// The type line of a face-down permanent that the effect which turned it face down gave a
    /// subtype: "Artifact Creature — Cyberman", "Land — Forest". Both players are told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down_type: Option<String>,
    /// The abilities of a face-down permanent that the effect which put it there listed, as rules
    /// text with one paragraph for each. Both players are told. Its ward is `ward` instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down_rules: Option<String>,
    /// The name a copy's exception or an effect gives, which the title shows, not `name`'s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_name: Option<String>,
    /// On the battlefield: the keyword abilities it has after continuous effects, printed and
    /// gained alike ([CR 613.1f](https://yawgatog.com/resources/magic-rules/#R6131f): "Layer
    /// 6: Ability-adding effects, keyword counters, ability-removing effects, and effects that
    /// say an object can't have an ability are applied"), so one gained this turn shows.
    pub keywords: Vec<Keyword>,
    /// On the battlefield: the abilities it has gained and lost, which its printed text does
    /// not show and the table marks. Gained ones come first, each in [`MarkedAbility`]'s order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ability_changes: Vec<AbilityChange>,
    /// A face-down permanent's or spell's "Ward {2}", told to both players (CR 702.21a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ward: Option<String>,
    /// The controller's devotion to the colors the permanent's ability counts (CR 700.5).
    /// This count does not include changes to the creature's power or toughness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub devotion: Option<u64>,
    /// The charge counters on a face-up permanent with a station symbol, and its symbols.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub station: Option<StationView>,
    /// The evidence that a cost of the card collects, told only to the player who may pay it: a
    /// cost to cast it from their hand or graveyard, or to activate its ability on the
    /// battlefield.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<EvidenceView>,
    /// The creature cards in its controller's graveyard, for a card with an undergrowth ability
    /// (CR 207.2c) in the viewer's hand, or a spell with one on the stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undergrowth: Option<u32>,
    /// The party of its controller, or of its owner in a hand, for a card that counts one: a
    /// permanent, a spell, or a card in a hand that the viewer knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<PartyView>,
    /// The card has escape (CR 702.138), its own or one that an effect grants it, for the broken chain
    /// the table draws on it: in the viewer's hand, in any graveyard and on the stack. A spell
    /// has it whichever way it was cast ([`PaidCost::Escape`] says which).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub escape: bool,
    /// The numbers lit up on an Attraction the viewer sees, and which printing has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attraction: Option<AttractionView>,
    /// On the battlefield: the permanents that keep this creature from attacking some players,
    /// which the inspector names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_limit: Option<AttackLimitView>,
    /// Live counts for conditional abilities, shown only when the player inspects the object.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition_progress: Vec<ConditionProgress>,
    /// In its owner's hand, told only to its owner: what casting it would cost now in `{...}`
    /// notation, when cost reductions or increases (CR 601.2f) make that differ from its mana
    /// cost, as affinity for artifacts does. The card in hand shows it in place of the printed.
    /// In a graveyard, told to every player: the mayhem cost of a card that its discarder may
    /// cast from there this turn in no other way (CR 702.187b).
    /// On top of the viewer's library, where they may cast it for life rather than its mana
    /// cost (CR 118.9): the life, as "4 life".
    /// In the viewer's graveyard, where they may cast it for life beside its other costs
    /// (CR 118.8): both, as "{2}, 3 life" ([`ObjectView::costs_life`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// On the battlefield: its face up has a mana ability ([CR 605.1a]): "An activated ability
    /// is a mana ability if it meets all of the following criteria", one of which is that "it
    /// could add mana to a player’s mana pool when it resolves", as a Treasure's "{T}: Add"
    /// does. The table stands a noncreature artifact with one among the lands.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mana_ability: bool,
    /// On the battlefield: the mana that a land makes now, where an effect has it make other
    /// types of mana than its own abilities would (CR 106.12b). The card's picture is then wrong,
    /// so the table and the inspector say what comes out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub makes_mana: Option<MadeMana>,
    pub attached_to: Option<ObjectId>,
    /// The permanent that exiled it until it leaves (CR 610.3).
    pub exiled_by: Option<ObjectId>,
    /// The object whose linked ability exiled it, if that object's other abilities may still
    /// find it among the cards "exiled with" it
    /// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)). For a card with
    /// cipher or haunt, the creature it is encoded on or haunts.
    pub exiled_with: Option<ObjectId>,
    /// Phased out ([CR 702.26b]): on the battlefield by its zone, and treated as though it
    /// does not exist.
    ///
    /// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub phased_out: bool,
    /// In the merged zone: the merged permanent this card is part of, drawn under it
    /// ([CR 731.2]).
    ///
    /// [CR 731.2]: https://yawgatog.com/resources/magic-rules/#R7312
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_of: Option<ObjectId>,
    /// On the battlefield, for a card a copy effect gives another card's values: the name of
    /// the card it really is ([CR 707.2]), while `name` is the copied card's.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub really: Option<String>,
    /// On the battlefield: the value it chose as it entered, by name ("Red", "Goblin",
    /// "Counterspell", "Another card")
    /// ([CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a)).
    /// In any zone, the colors circled on a card the viewer knows ("White and Blue").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,
    /// The chosen value names a player, so the inspector can label it without guessing
    /// from the spelling of a card name.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chosen_player: bool,
    /// On the battlefield, for a permanent that chose an anchor word: the paragraph of its text
    /// that the word gives it, "• Sultai — Whenever ...", empty where the word gives this card
    /// nothing, as for a Siege that became a copy of another
    /// ([CR 607.2m](https://yawgatog.com/resources/magic-rules/#R6072m)). The face dims the
    /// paragraphs of the other words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchored: Option<String>,
    /// On the battlefield, in a hand and on the stack, for a card that reads what was noted as
    /// its player drafted: the highest number noted, or the names or creature types, one value
    /// to a line. Every player may look at them
    /// ([CR 905.2b](https://yawgatog.com/resources/magic-rules/#R9052b)). Absent where there
    /// is no name or type to show. On the battlefield also the results of dice stored on a
    /// permanent, "5, 3, 3, 1, 1"
    /// ([CR 706.8a](https://yawgatog.com/resources/magic-rules/#R7068a)).
    /// A permanent that noted the mana spent on an activation, as Ice Cauldron does, has its
    /// symbols here instead, as "{U}{U}".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noted: Option<String>,
    /// Rules text and type lines that differ from the printed face. A text change can
    /// alter either (CR 612.1), and a copy exception can add a subtype (CR 707.9b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_line: Option<String>,
    /// On the battlefield: the rules text of each ability that another object grants it, one
    /// paragraph each ([CR 113.2c](https://yawgatog.com/resources/magic-rules/#R1132c)), as
    /// The Tabernacle at Pendrell Vale gives every creature an upkeep trigger. The printed
    /// text has no paragraph for them, and `text` stays none: nothing changed the text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub granted: Vec<String>,
    /// A custom token's colors, including an empty list for colorless tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_colors: Option<Box<[String]>>,
    /// The record key of this token or emblem's printing, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_printing: Option<Box<str>>,
    pub combat: Option<Combat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_counters: Vec<NamedCounter<i64>>,
    /// The permanent stays tapped the next time it would untap: a tapped permanent with a stun
    /// counter (CR 122.1d).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub doesnt_untap: bool,
    /// This permanent wears a shield while damage is prevented or redirected this turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shielded: bool,
    /// On the battlefield: a resolved effect says that this creature assigns no combat damage
    /// (CR 510.1a), as after Ophidian's controller draws. The inspector says so.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub assigns_no_combat_damage: bool,
    /// On the battlefield: the permanent does not untap during its controller's next untap
    /// step ([CR 502.3]), because an effect marked it (Frost Breath, an exerted creature).
    /// MTG Arena shows an exerted creature with a mark of its own. A stun counter is
    /// `doesnt_untap` instead.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skips_next_untap: bool,
    /// On the battlefield: the creature is renowned ([CR 702.112b](https://yawgatog.com/resources/magic-rules/#R702112b)).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub renowned: bool,
    /// On the battlefield: the creature it is paired with by soulbond ([CR 702.95e]), while the
    /// pair holds. Each creature of a pair names the other.
    ///
    /// [CR 702.95e]: https://yawgatog.com/resources/magic-rules/#R70295e
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_with: Option<ObjectId>,
    /// On the battlefield, while it stays tapped: the other permanents an effect it holds lasts on
    /// only that long ([CR 611.2b]): the creature it took control of, or one it keeps tapped. A
    /// table outlines them with it when either is pointed at.
    ///
    /// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holds: Vec<ObjectId>,
    /// In the viewer's own hand: the viewer picked it in a hidden pick of the resolution that
    /// is paused, which moves the picked cards once every player has picked ([CR 101.4a]).
    /// The card remains in the hand; never set for an opponent's card, so the other seat cannot
    /// identify which opposing card was chosen early. On the battlefield: any player picked the
    /// permanent so, to sacrifice it, which every player sees.
    ///
    /// [CR 101.4a]: https://yawgatog.com/resources/magic-rules/#R1014a
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden_pick: bool,
    /// In the viewer's own library: the viewer knows the card and the opponent does not, as
    /// for a card the viewer looks at while resolving a look at the top of their library. The
    /// inspector says so under the card, as MTG Arena's "Private Information" note does.
    /// Never set for the opponent's cards.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
    /// A rule keeps this library's current top card revealed to every player. A card
    /// remembered from a previous look or reveal does not get the open preview.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub revealed_top: bool,
    /// In a player's own graveyard: that player may cast or play it from there, under
    /// flashback, escape or another permission, whatever the step and whether they could pay.
    /// The table shows it at the end of its owner's hand row, face up and ringed apart from the
    /// cards really in it, as MTG Arena does. In a shared graveyard it is set only for the
    /// viewer's permissions.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub castable_from_graveyard: bool,
    /// With `castable_from_graveyard`: a split card whose half with aftermath is all that may be
    /// cast. The table shows that half alone, as MTG Arena does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_aftermath: bool,
    /// In an opponent's hand: the viewer may play the card from there, whatever the step and
    /// whether they could pay. The table shows it at the end of the viewer's hand row.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub playable_from_their_hand: bool,
    /// In exile: the viewer knows the card's face and has permission to play a face
    /// from there this turn, regardless of the current step or whether they could pay, or the card is the viewer's prepare spell copy.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub castable_from_exile: bool,
    /// In exile: the viewer knows the card's face and has a casting permission that opens
    /// after this turn. If another permission is available this turn, the card is marked
    /// by the current permission instead.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub castable_from_exile_later: bool,
    /// The opponent whose hand row shows this public exiled card. This was first used
    /// for adventures, so keep the original wire name for recorded games.
    #[serde(
        rename = "opponentAdventure",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub opponent_exile_player: Option<Side>,
    /// In exile: the card entered exile during the current turn, for the inspector's
    /// "Entered Exile this turn." line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub entered_exile_this_turn: bool,
    /// In exile: the duration of an active casting permission on this card, visible to any
    /// viewer who knows the card's face so the inspector can show "May Play Until End of Turn".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exile_permission: Option<CastDuration>,
    /// In exile: why this card may be cast from exile, by casting kind, so the table can show the
    /// matching badge (an open book for an adventure, a warp mark for warp). Every viewer has the
    /// kind of a card on an adventure, an airbent card and a plotted card, and only the player
    /// who may cast it has a warped card's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exile_cast_kind: Option<ExileCastKind>,
    /// In exile: the card is foretold, from its casting permission's status, for the label the
    /// table draws on it. It is labelled only in its owner's view, since the opponent does not
    /// know its face ([CR 702.143a]).
    ///
    /// [CR 702.143a]: https://yawgatog.com/resources/magic-rules/#R702143a
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exile_status: Option<ExileStatus>,
    /// On the battlefield: the designations it has that no counter or status shows, a
    /// Class's level, a solved Case and a prepared creature, in that order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub designations: Vec<DesignationView>,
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

/// Whether a count is zero, which a view leaves out.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
const fn is_zero(n: &u8) -> bool {
    *n == 0
}
