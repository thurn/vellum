//! The [`Sink`] executed events go to for the UI or a replay, which keeps beside each event
//! what it came from ([`crate::cause`]).
//!
//! Implements: none. Collects executed events for consumers.

use vellum_card::{AbilityIx, CounterKind, FaceIx, ObjectAbility};

use super::{Event, Tagged};
use crate::asking::Asking;
use crate::bitboard::Bitboard;
use crate::cause::{Cause, Scopes, StackIx, Tag};
use crate::chance::Chance;
use crate::chosen::ChosenValue;
use crate::copiable::Copiable;
use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::object::{Attachment, ObjectRef};
use crate::relayout::Relayout;
use crate::stack::{AbilityRef, StackEntry, TriggeredAbility};
use crate::state::Zone;
use crate::store::Duration;

/// What is one object's own as the tokens or cards of one instruction enter together
/// ([`Sink::kinds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OwnEntry<L: Layout = Small> {
    pub token: L::Slot,
    /// The face up, for a token copy that of what it copies (see CR 707.8a).
    pub face: FaceIx,
    /// The X of an X/X token it copies, and the creator of a token that names it.
    pub inherited: crate::memos::Inherited<L>,
    /// What it enters attached to.
    pub attach: Option<Attachment<L::Slot>>,
    /// Who it enters under the control of, in place of the whole batch's.
    pub controller: Option<Seat>,
}

/// The counters put while damage is dealt at one time, or by one instruction on players, kept
/// until all of it is done, so that an ability on "one or more counters" triggers once for each
/// permanent and each player given some ([`Sink::counters_put`]).
#[derive(Debug, Default)]
pub struct CountersAtOnce<L: Layout = Small> {
    /// Each placement on a permanent, with the kind, how many and who put them.
    pub on_permanents: Vec<Option<PlacedOnPermanent<L>>>,
    /// Each player given counters, who put them and how many in all.
    pub on_players: Vec<(Seat, Seat, L::Count)>,
}

/// A permanent dealt damage as counters, who puts them and how many.
pub type CountersOfDamage<L> = (ObjectRef<L>, Seat, <L as Layout>::Count);

/// One placement of counters on a permanent: it, the kind, how many and who put them, `None` for
/// its controller.
type PlacedOnPermanent<L> = (
    ObjectRef<L>,
    CounterKind,
    <L as Layout>::Count,
    Option<Seat>,
);

/// The copy effect a permanent of the batch of moves under way enters with ([`Sink::copies`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EnteringCopy<L: Layout = Small> {
    /// The permanent.
    pub copier: L::Slot,
    /// The side up before the copy effect, for a double-faced permanent.
    pub original_face: FaceIx,
    /// The copiable values it takes.
    pub values: Copiable<L>,
    /// How long it has them: as long as it stays, or "until end of turn".
    pub duration: Duration,
}

/// The filler of the list's empty places ([`Sink::copies`]).
impl<L: Layout> Default for EnteringCopy<L> {
    fn default() -> Self {
        EnteringCopy {
            copier: Default::default(),
            original_face: FaceIx::FRONT,
            values: Copiable::default(),
            duration: Duration::Indefinite,
        }
    }
}

/// The "When you do" ability of a permanent that chose what to enter as a copy of
/// ([`vellum_card::Rewrite::EnterAsCopy`]). The permanent has the copied values by the time
/// the ability triggers, so this names the card and face that print it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LinkedCopy<L: Layout = Small> {
    /// The permanent that chose.
    pub copier: L::Slot,
    pub card: L::Card,
    pub face: FaceIx,
    /// The "When you do" ability, if the choice has one.
    pub ability: Option<AbilityIx>,
    /// The keywords that it gains until end of turn, for "If you do, it gains haste until end of
    /// turn" ([`vellum_card::Rewrite::EnterAsCopyThenGain`]).
    pub gains: vellum_card::Keywords,
    /// The player who chose, under whose control the permanent enters.
    pub controller: Seat,
    /// The object it copied, as it was when it was chosen.
    pub copied: ObjectRef<L>,
}

/// A permanent that a replacement effect of another permanent exiles instead of having it die
/// ([`vellum_card::Rewrite::ExileLinked`], [`vellum_card::Rewrite::ExileAndTakeTurn`]), kept from the choice of the effect until the batch has
/// moved and the rest of the effect is done. The other permanent may leave in the same batch,
/// so this names the card and face that print the ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExiledBy<L: Layout = Small> {
    /// The permanent that would have died, as it was on the battlefield.
    pub exiled: ObjectRef<L>,
    /// How many identical tokens that permanent stands for ([`crate::State::multiplicity`]), each of
    /// which would have died.
    pub tokens: u64,
    /// The permanent with the ability, and the ability.
    pub source: ObjectRef<L>,
    pub card: L::Card,
    pub face: FaceIx,
    pub ability: AbilityIx,
    pub controller: Seat,
}

/// What becomes of the cards of [`ReturnedLater`] once the batch has moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AfterMoved<L: Layout = Small> {
    /// This delayed ability, of the face whose spell or ability started the effect, returns them.
    Returns(AbilityRef<L, TriggeredAbility>),
    /// Nobody can play them in their owner's hand until that player's next turn
    /// ([`vellum_card::Rewrite::ToHandRevealedUnplayable`]). The card is the permanent's, whose
    /// ability says so.
    Barred(L::Card),
}

/// The cards of one permanent that a lasting replacement effect exiles until the next end step
/// ([`vellum_card::Rewrite::ExileUntilNextEndStep`]), kept from the choice of the effect until the
/// batch has moved and a delayed ability waits to return them, or that its own ability returns to a
/// hand instead of its dying ([`AfterMoved`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReturnedLater<L: Layout = Small> {
    /// The card that represents the permanent, and those under a merged one.
    pub cards: Bitboard<L::Slot>,
    pub then: AfterMoved<L>,
}

/// Where executed events go for the UI or a replay (§8.2, step 6). Search leaves it off.
///
/// A recording sink keeps a [`Tag`] beside each event, written from the scope the rules have
/// open ([`Sink::enter`]) and the group ([`Sink::together`]). Tags are no part of an
/// [`Event`], so trigger matching never reads one, and a sink that is off keeps neither: a
/// scope or a group costs it one branch to open and one to close, and an event nothing more
/// than it did.
#[derive(Debug, Default)]
pub struct Sink<L: Layout = Small> {
    pub(super) events: Vec<Event<L>>,
    /// The tag of each event, in step with `events`.
    pub(super) tags: Vec<Tag<L>>,
    pub(super) scopes: Scopes<L>,
    /// Where in `events` the first event of the batch being kept is ([`Sink::push_joined`]).
    pub(super) batch: usize,
    pub(super) on: bool,
    pub(super) automatic_looks: bool,
    /// The work done since the scratch last took the counts: the sink goes everywhere the
    /// engine does it.
    pub work: Work,
    /// The game's chance, lent by the session for the calls that play its game on: what the
    /// knowledge chokepoints and coin flips record or replay ([`crate::chance`]).
    pub chance: Option<Box<Chance>>,
    /// While a paused body runs again, the cards its earlier runs revealed that no player
    /// knew as the resolution began. The run starts from that knowledge, so it reveals them
    /// again; chance counts each as revealed already, once ([`crate::chance`]).
    pub revealed: Bitboard<L::Slot>,
    /// The answers of a run that may pause at a question from any depth of the rules
    /// ([`crate::asking`]).
    pub asking: Asking<L>,
    /// The values the permanents of the batch of moves under way chose as they enter
    /// ([`crate::Memo::Chosen`]), from their choice, made before any of them moves, until
    /// they have entered. Here rather than beside each move, which every zone move would pay
    /// to carry. A fixed list, so that no move allocates (architecture §18): a fifth value in
    /// one batch is [`crate::fixed::Full`].
    pub chosen: L::Queue<(L::Slot, ChosenValue<L>), 4>,
    /// The opponent that each permanent of the batch of moves under way had secretly chosen for it as
    /// it enters ([`vellum_card::Rewrite::ChooseOpponentSecretly`]), and the player who chose, until
    /// it has entered. Empty without allocating, as `linked` is.
    pub chosen_secretly: Vec<(L::Slot, ChosenValue<L>, Seat)>,
    /// The copiable values the permanents of the batch of moves under way enter as copies of
    /// (see [CR 707.5]): "An object that enters the battlefield 'as a copy' or 'that's a copy' of
    /// another object becomes a copy as it enters the battlefield." Kept as `chosen` is, from
    /// the choice until the permanent's copy effect starts as it arrives. A form a permanent
    /// chose as it enters ([`vellum_card::Rewrite::EntersAsForm`]) is one of these too: its own
    /// values with the form's exception.
    ///
    /// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
    pub copies: L::Queue<EnteringCopy<L>, 4>,
    /// The "When you do" abilities and the "If you do" keywords linked to those choices, from the
    /// choice until the permanent arrives and the ability triggers. Beside `copies`, and empty without
    /// allocating, so that a game with no such card pays nothing for it.
    pub linked: Vec<LinkedCopy<L>>,
    /// The counters that have no place in what the permanents of the batch of moves under way enter
    /// with, each after the permanent that enters: those of the permanent it copies
    /// ([`vellum_card::Rewrite::EnterAsCopyWithCopiedCounters`]), one of each kind on another
    /// ([`vellum_card::Rewrite::WithEachCounterKindOn`]), or one for each keyword of the cards it
    /// discards ([`vellum_card::EntryAction::DiscardForCounters`]). Counters noted as the permanent
    /// was exiled wait here too. Each ends with whether it is of the permanent it copies, which a
    /// choice of copy made again takes back. Empty without allocating, as `linked` is.
    pub copied_counters: Vec<(L::Slot, vellum_card::CounterKind, L::Count, bool)>,
    /// The permanents of the batch of moves under way that a replacement effect exiles instead
    /// of having them die, and then does something more. Empty without allocating, as `linked` is.
    pub exiled_by: Vec<ExiledBy<L>>,
    /// The cards of the batch of moves under way that a lasting replacement effect exiles until the
    /// next end step ([`vellum_card::Rewrite::ExileUntilNextEndStep`]), those of one permanent
    /// together, with the delayed ability that returns them. Empty without allocating, as `linked`
    /// is.
    pub returned_later: Vec<ReturnedLater<L>>,
    /// The objects of the batch of moves being prepared that a replacement effect exiles, each with
    /// who controls the spell or ability whose effect it is, or nobody for a rule of the game. Kept
    /// only in a game where something triggers on objects put into exile. Empty without allocating,
    /// as `linked` is.
    pub exiled_instead_by: Vec<(L::Slot, Option<Seat>)>,
    /// The objects of the batch of moves being prepared that an effect used up by one event gives
    /// counters as they enter ([`vellum_card::Replaced::NextEnter`]), each with the card that
    /// started the effect and its timestamp. The batch ends those effects before it moves. Empty
    /// without allocating, as `linked` is.
    pub entered_once: Vec<(L::Slot, L::Card, u16)>,
    /// The cards the permanents of the batch of moves under way exiled as they enter
    /// ([`vellum_card::EntryAction::ExileFromGraveyard`]), each after the permanent, until it
    /// has entered and the cards are exiled with it. Empty without allocating, as `linked` is.
    pub exiled: Vec<(L::Slot, L::Slot)>,
    /// The permanents that those of the batch of moves under way chose as they enter
    /// ([`vellum_card::Rewrite::ChoosePermanent`]), each after the one that chose it, until that
    /// has entered. Empty without allocating, as `linked` is.
    pub chosen_permanents: Vec<(L::Slot, L::Slot)>,
    /// The emblems that the permanents of the batch of moves under way give as they enter
    /// ([`vellum_card::Rewrite::Also`]), each with the permanent, the player who gets it and its
    /// card, until that permanent has entered. Empty without allocating, as `linked` is.
    pub emblems: Vec<(L::Slot, Seat, L::Card)>,
    /// The cards that a resolving ability is putting onto the battlefield, with that ability,
    /// until they have entered. Kept only in a game with
    /// [`crate::Capability::ChecksEnteredWithAbility`]. Here rather than beside each move, which
    /// every zone move would pay to carry.
    pub put_by: Option<PutBy<L>>,
    /// The replacement effects of permanents that have applied to the draw being made, or to
    /// a draw that replaced it, each as its permanent and its ability, which may be one of a
    /// card under a merged permanent ([`ObjectAbility::Merged`]): a draw
    /// made by their instructions is a modified event, which they do not apply to again
    /// (see [CR 614.5]): "A replacement effect doesn't invoke itself repeatedly; it gets only one
    /// opportunity to affect an event or any modified events that may replace that event."
    /// Empty between draws.
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    pub applied: L::Queue<(ObjectRef<L>, ObjectAbility), 8>,
    /// The effects of resolved spells and abilities that replace each draw of a player
    /// ([`crate::state::NextDraw::each_draw`]) and have applied to the draw being made, or to a
    /// draw that replaced it, each by its timestamp: beside `applied`, for the same rule. Empty
    /// between draws, without allocating.
    pub applied_draws: Vec<u16>,
    /// The cards each player has drawn, by seat, as a running total that wraps. An instruction
    /// to draw reads the difference across its draws, which counts those a replacement of one
    /// of them had that player make. It is not part of the game state.
    pub drawn_tally: [u64; Seat::MAX],
    /// The player who takes the cards of the batch of moves under way out of a shared library
    /// or graveyard and owns them from then on, where the move is to somewhere other than the
    /// battlefield: the player an instruction names as doing it, or else the controller of the
    /// spell or ability. Set for the length of one batch, as `chosen` is, and read only in a
    /// game whose zones are shared, or, of a move to the battlefield, in one with a card that asks
    /// who put a permanent there ([`crate::trackers::Count::NontokensPut`]).
    pub taker: Option<Seat>,
    /// The controller of the resolving spell or ability that causes the discard, destruction,
    /// sacrifice or other move to a graveyard under way, for "if a spell or ability an opponent controls causes you to discard
    /// this card" (`vellum_card`'s `Replaced::DiscardedByOpponent`) and "causes a land to be put
    /// into your graveyard" (`TriggerEvent::PutIntoGraveyardByOpponent`). Set for the length of
    /// that move, and `None` for one that no spell or ability causes as it resolves: a cost of
    /// casting or activating, a state-based action, and the cleanup step's discard.
    pub moved_by: Option<Seat>,
    /// The cards whose discard under way pays a cost as a spell or ability resolves. `moved_by`
    /// names that spell or ability for them too, but a cost is not an effect (`vellum_card`'s
    /// `Rewrite::EffectDiscardToTop`). One batch may hold these beside an effect's discards.
    pub paying: Bitboard<L::Slot>,
    /// While an instruction records discards, the cards revealed on their way to a library,
    /// with the players who discarded them. A shuffle can reassign their slots (see CR 701.20d).
    pub revealed_discards: Option<Vec<(Seat, Copiable<L>)>>,
    /// The spell whose instructions are being carried out, for "whenever a [filter] spell causes
    /// you to gain life" (`vellum_card`'s `TriggerEvent::GainsLifeFromSpell`): it causes all that
    /// they do, the lifelink of a source it has deal damage and what a replacement effect makes
    /// of it among them, though the replacement is some permanent's ability. `None` while an
    /// ability from the stack resolves or a mana ability interrupts the spell, and outside any
    /// resolution, so life gained as a cost has no spell here.
    pub resolving_spell: Option<ObjectRef<L>>,
    /// The player who controls the spell or ability whose instructions are being carried out, for
    /// "if a spell or ability would cause its controller to gain life" (`vellum_card`'s
    /// `Replaced::GainLifeByOwnSpellOrAbility`): any ability, one that is on no stack among them,
    /// as a mana ability or the replacement effect of a static ability. `None` outside all of
    /// them, so nobody's spell or ability causes the lifelink of combat damage.
    pub resolving_for: Option<Seat>,
    /// The life that the teammates of the player now losing some are yet to lose in the same event,
    /// where they share one life total: each loses their own, one after the other, though it is all
    /// lost at once. What replaces a loss that would leave the total at 0 or less counts it, and
    /// sets it to 0 when it replaces theirs too. 0 outside such an event.
    pub teammates_lose: i64,
    /// The damage being dealt back because a shield prevented it, one inside the other, each as its
    /// first source and its amount ([`vellum_card::KeywordEffect::ReflectPrevented`]). The rules find
    /// two shields that deal the same damage back and forth by it. Empty without allocating, as
    /// `linked` is.
    pub reflected: Vec<(ObjectRef<L>, L::Count)>,
    /// The token stacks split while dealing back one damage event. Each entry names the
    /// original source, one of its current groups and the number of tokens in that group.
    /// All shields that prevented that damage use the same order of tokens (see CR 615.5).
    pub reflected_parts: Vec<(ObjectRef<L>, ObjectRef<L>, u64)>,
    /// For the tokens of a stack about to be put into a graveyard, whether their controller put
    /// them on top of their library instead, asked before they move: one answer for each slot.
    pub on_top: Vec<(L::Slot, bool)>,
    /// The permanent entering that last had an opponent's hand looked at, and whose hand, for
    /// the choice that follows the look ([`crate::Decision::filter`]). Set and read within one
    /// run of the entry, as `chosen` is.
    pub looked: Option<(L::Slot, Seat)>,
    /// The merged or melded commanders of the batch of moves under way whose owners chose the
    /// command zone instead of a hand or library (see CR 903.9c), each with that hand or
    /// library: the permanent's other cards go there and its commander cards to the command
    /// zone. Kept as `chosen` is, from the choice until the batch has moved.
    pub parted: L::Queue<(L::Slot, Zone), 2>,
    /// The commander cards under the merged permanents of [`Sink::parted`] that the batch moves
    /// straight to the command zone, whatever zone the permanent goes to, so that they can keep
    /// its stickers (see CR 123.5c). Set as the batch is about to move and emptied once it has.
    pub command_bound: Bitboard<L::Slot>,
    /// The tokens of the batch under way that a replacement effect added to those an effect
    /// creates (`vellum_card`'s `Rewrite::PlusToken`): they enter as the others do, tapped,
    /// attacking or with counters, but have none of what is each other token's own. Empty but
    /// while they enter.
    pub added: Bitboard<L::Slot>,
    /// Whether the batch of moves under way exiles its cards face down. They are turned face down
    /// once they have moved, so what is noted of a card as it is put into exile asks this. False but
    /// while they move.
    pub exiling_face_down: bool,
    /// The objects that the instructions being carried out instead of a player losing the game leave
    /// where they are: those that died in the same event, which so are not shuffled away with the
    /// rest (`vellum_card`'s `Replacement::IF_YOU_WOULD_LOSE`). Empty but while they are carried out.
    pub left_behind: Bitboard<L::Slot>,
    /// What is each object's own of the batch under way, where tokens of several kinds enter
    /// together, as copies of several permanents do, or cards each attached to its own host. Empty but while they enter, and without
    /// allocating, as `linked` is: tokens of one kind say it in how they enter.
    pub kinds: Vec<OwnEntry<L>>,
    /// The counters put so far of those that count as put at one time, only while they are being
    /// put and only in a game with an ability that listens for counters put.
    pub counters_put: Option<Box<CountersAtOnce<L>>>,
    /// The -1/-1 counters that damage of several sources with infect or wither puts at one time:
    /// the permanent, who puts them and how many. Kept only while that damage is dealt, and only
    /// where an effect may replace counters, which it does once for all of them.
    pub counters_of_damage: Option<Vec<CountersOfDamage<L>>>,
}

/// Cards that a resolving ability puts onto the battlefield, and the ability ([`Sink::put_by`]).
#[derive(Clone, Copy, Debug)]
pub struct PutBy<L: Layout> {
    pub cards: Bitboard<L::Slot>,
    /// The object the ability is of.
    pub source: ObjectRef<L>,
    /// The card the ability is printed on, and its number there.
    pub card: L::Card,
    pub ability: u8,
}

/// The scopes a sink had open, which [`Sink::save_scopes`] took.
#[derive(Debug)]
pub struct SavedScopes<L: Layout>(Option<Scopes<L>>);

/// Counts of the engine's work below `next` and `apply`, moved into the scratch's
/// `Counts` when they return.
#[derive(Clone, Copy, Debug, Default)]
pub struct Work {
    /// Events executed, kept or not.
    pub events: u64,
    pub layer_recomputes: u64,
    /// Trials of whether one continuous effect depends on another, each applying one to the
    /// layer results and undoing it (see CR 613.8a).
    pub dependency_trials: u64,
    pub solver_runs: u64,
}

impl<L: Layout> Sink<L> {
    /// Lends the sink the game's chance, or with none takes it back: from then on the calls
    /// given this sink record each random event's outcome, or replay a record
    /// ([`crate::chance`]).
    pub fn set_chance(&mut self, chance: Option<Chance>) {
        self.chance = chance.map(Box::new);
    }

    /// Takes back the chance lent to the sink, if any.
    pub fn take_chance(&mut self) -> Option<Chance> {
        self.chance.take().map(|c| *c)
    }

    /// The events since the last drain, oldest first, without their tags.
    pub fn drain(&mut self) -> std::vec::Drain<'_, Event<L>> {
        self.tags.clear();
        self.events.drain(..)
    }

    /// The events since the last drain, oldest first, each with its tag.
    pub fn drain_tagged(&mut self) -> impl Iterator<Item = Tagged<L>> + '_ {
        self.take_from(0)
    }

    pub fn events(&self) -> &[Event<L>] {
        &self.events
    }

    /// The tag of each of [`Sink::events`], in step with them.
    pub fn tags(&self) -> &[Tag<L>] {
        &self.tags
    }

    /// How many events it holds.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Takes the events after the first `len`, those of a body run replayed (§7.3), with
    /// their tags.
    pub fn take_from(&mut self, len: usize) -> impl Iterator<Item = Tagged<L>> + '_ {
        let tags = self.tags.drain(len..);
        let events = self.events.drain(len..);
        events.zip(tags).map(|(event, tag)| Tagged { event, tag })
    }

    /// Drops the events after the first `len`, and their tags: those of a body run discarded
    /// (§7.3), or of a game run on until a capacity of its layout ran out, to be run again in
    /// a wider one.
    pub fn truncate(&mut self, len: usize) {
        self.events.truncate(len);
        self.tags.truncate(len);
    }

    /// The same events and tags in layout `M`, recorded or not as this sink records them. No
    /// scope is open between the engine's calls, and a game run on until a capacity ran out
    /// left its own behind, so the new sink starts with none.
    pub fn relayout<M: Layout>(&self) -> Sink<M> {
        Sink {
            events: self.events.iter().map(Relayout::relayout).collect(),
            tags: self.tags.iter().map(Relayout::relayout).collect(),
            scopes: Scopes::default(),
            batch: self.batch,
            on: self.on,
            automatic_looks: self.automatic_looks,
            work: self.work,
            chance: self.chance.clone(),
            revealed: crate::relayout::bits(self.revealed),
            // Between the engine's calls no run is under way, and no draw is being made.
            asking: Asking::default(),
            chosen: Default::default(),
            copies: Default::default(),
            linked: Vec::new(),
            copied_counters: Vec::new(),
            exiled_by: Vec::new(),
            returned_later: Vec::new(),
            exiled_instead_by: Vec::new(),
            entered_once: Vec::new(),
            exiled: Vec::new(),
            chosen_secretly: Vec::new(),
            chosen_permanents: Vec::new(),
            emblems: Vec::new(),
            put_by: None,
            applied: Default::default(),
            applied_draws: Vec::new(),
            drawn_tally: [0; Seat::MAX],
            taker: None,
            moved_by: None,
            paying: Bitboard::EMPTY,
            revealed_discards: None,
            resolving_spell: None,
            resolving_for: None,
            teammates_lose: 0,
            reflected: Vec::new(),
            reflected_parts: Vec::new(),
            on_top: Vec::new(),
            looked: None,
            parted: Default::default(),
            command_bound: Bitboard::EMPTY,
            added: Bitboard::EMPTY,
            left_behind: Bitboard::EMPTY,
            exiling_face_down: false,
            kinds: Vec::new(),
            counters_put: None,
            counters_of_damage: None,
        }
    }

    /// Opens a scope: until [`Sink::leave`], the events kept are tagged with `cause`, which
    /// is given the spell or ability the scope around this one names, if any. Scopes nest,
    /// and with none open the cause is [`Cause::Rules`]. A sink that is off never asks for
    /// the cause.
    #[inline]
    pub fn enter(&mut self, cause: impl FnOnce(Option<StackIx>) -> Cause<L>) {
        if self.on {
            self.open(cause(self.scopes.entry()));
        }
    }

    /// Opens the scope of `player`'s own action, about the spell or ability the scope around
    /// it names: a cost paid as that one resolves.
    #[inline]
    pub fn enter_action(&mut self, player: Seat) {
        self.enter(|entry| Cause::Player { player, entry });
    }

    /// Opens the scope of an effect of an ability of `source` that is not on the stack,
    /// about the spell or ability the scope around it names.
    #[inline]
    pub fn enter_source(&mut self, source: impl FnOnce() -> ObjectRef<L>) {
        self.enter(|entry| Cause::Object {
            source: source(),
            entry,
        });
    }

    /// Opens the scope of the resolution of the spell or ability the state has just taken off the
    /// top of its stack, which then holds `below` entries (see [CR 608.1]). The entry keeps its place
    /// until [`Sink::resolved`] says it left.
    ///
    /// [CR 608.1]: https://yawgatog.com/resources/magic-rules/#R6081
    #[inline]
    pub fn enter_resolution(&mut self, below: impl FnOnce() -> usize) {
        if self.on {
            self.open_resolution(below());
        }
    }

    #[cold]
    #[inline(never)]
    fn open(&mut self, cause: Cause<L>) {
        self.scopes.enter(cause);
    }

    #[cold]
    #[inline(never)]
    fn open_resolution(&mut self, below: usize) {
        self.scopes.resolve(below);
    }

    #[cold]
    #[inline(never)]
    fn close(&mut self) {
        self.scopes.leave();
    }

    /// Closes the innermost scope.
    #[inline]
    pub fn leave(&mut self) {
        if self.on {
            self.close();
        }
    }

    /// Opens a group: the events kept until [`Sink::apart`] happened as one event of the
    /// rules ([`Tag::together`]). A group opened inside another is part of it.
    #[inline]
    pub fn together(&mut self) {
        if self.on {
            self.join();
        }
    }

    /// Closes the group [`Sink::together`] opened.
    #[inline]
    pub fn apart(&mut self) {
        if self.on {
            self.part();
        }
    }

    /// Opens a group as [`Sink::together`] does, of which the event kept last is part: what the
    /// rules do "immediately after" an event, with nothing between (see [CR 610.3]).
    ///
    /// [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103
    #[inline]
    pub fn together_with_last(&mut self) {
        if self.on {
            self.rejoin();
        }
    }

    #[cold]
    #[inline(never)]
    fn join(&mut self) {
        self.scopes.together(false);
    }

    #[cold]
    #[inline(never)]
    fn rejoin(&mut self) {
        self.scopes.together(!self.events.is_empty());
    }

    #[cold]
    #[inline(never)]
    fn part(&mut self) {
        self.scopes.apart();
    }

    /// Whether no scope or group is open, as between the engine's calls.
    pub fn is_idle(&self) -> bool {
        self.scopes.is_empty()
    }

    /// The scopes and groups open now, for a run that may stop at a question from any depth
    /// ([`crate::asking`]) to come back to with [`Sink::restore_scopes`]: a stopped run
    /// leaves open the scopes it entered on its way down. A sink that is off has none.
    pub fn save_scopes(&self) -> SavedScopes<L> {
        SavedScopes(self.on.then(|| self.scopes.clone()))
    }

    /// Closes every scope and group opened since `saved` was taken.
    pub fn restore_scopes(&mut self, saved: SavedScopes<L>) {
        if let SavedScopes(Some(scopes)) = saved {
            self.scopes = scopes;
        }
    }

    /// Notes that the entry now on top of the stack, which `entry` gives, arrived there.
    #[inline]
    pub fn arrived(&mut self, entry: impl FnOnce() -> StackEntry<L>) {
        if self.on {
            self.keep(Event::StackArrival { entry: entry() });
        }
    }

    /// Notes on the event just kept, an [`Event::StackArrival`] or an [`Event::Ability`], the
    /// words its entry reads its text through now ([`Tag::words`]). Nothing on a sink that is
    /// off, which kept no event and never asks `words`.
    #[inline]
    pub fn read_through(&mut self, words: impl FnOnce() -> vellum_card::Words) {
        if self.on
            && let Some(tag) = self.tags.last_mut()
        {
            tag.words = words();
        }
    }

    /// Records the modes and the words of the spell on the cast event just kept.
    /// See [CR 601.2b]: "If the spell is modal, the player announces the mode choice".
    ///
    /// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
    pub fn cast_modes(
        &mut self,
        entry: &StackEntry<L>,
        picks: vellum_card::ModePicks,
        words: vellum_card::Words,
    ) {
        use crate::CardId as _;
        if let Some(tag) = self.tags.last_mut() {
            tag.modes = Some((entry.card().wide(), entry.face(), picks));
            tag.words = words;
        }
    }

    /// Notes that the entry the state has just taken from `index` of its stack left it.
    #[inline]
    pub fn departed(&mut self, index: impl FnOnce() -> usize) {
        if self.on {
            let entry = self.scopes.place(index());
            self.depart(entry);
        }
    }

    /// Notes that the spell or ability that is resolving left the stack, as the last part of its
    /// resolution (see [CR 608.2n]: "As the final part of an ability's resolution, the ability is
    /// removed from the stack and ceases to exist.").
    ///
    /// [CR 608.2n]: https://yawgatog.com/resources/magic-rules/#R6082n
    #[inline]
    pub fn resolved(&mut self) {
        if self.on
            && let Some(entry) = self.scopes.resolving()
        {
            self.depart(entry);
        }
    }

    #[cold]
    #[inline(never)]
    fn depart(&mut self, entry: StackIx) {
        self.keep(Event::StackDeparture { entry });
        self.scopes.departed(entry);
    }

    /// Out of line, so that a sink that is off pays for a kept event only the branch around
    /// the call: the callers stay as small as when there was no tag to write.
    #[cold]
    #[inline(never)]
    pub(super) fn keep(&mut self, e: Event<L>) {
        self.events.push(e);
        let tag = self.scopes.tag();
        self.tags.push(tag);
    }

    /// Keeps an event of a batch: its first, or with `joined` one after, which is then of
    /// the first's group with whatever was kept between them, as a card the move revealed.
    #[cold]
    #[inline(never)]
    fn keep_batched(&mut self, e: Event<L>, joined: bool) {
        let at = self.events.len();
        self.keep(e);
        if joined {
            // A sink drained or cut since the first has no first to join.
            let first = self.batch.min(at);
            for tag in &mut self.tags[first + 1..] {
                tag.together = true;
            }
        } else {
            self.batch = at;
        }
    }

    /// Keeps an event only the UI reads, which no rule acts on and so counts as no work of
    /// the pipeline's: search pays one branch for it.
    pub fn note(&mut self, e: Event<L>) {
        if self.on {
            self.keep(e);
        }
    }

    /// Keeps an event as [`Sink::note`] does, as the effect of an ability of `source` that is
    /// not on the stack ([`Cause::Object`]), about the spell or ability the open scope names:
    /// the one event of a scope, without opening it.
    pub fn note_from(&mut self, source: Option<ObjectRef<L>>, e: Event<L>) {
        if self.on {
            self.keep_from(source, e);
        }
    }

    #[cold]
    #[inline(never)]
    fn keep_from(&mut self, source: Option<ObjectRef<L>>, e: Event<L>) {
        if let Some(source) = source {
            self.scopes.enter(Cause::Object {
                source,
                entry: self.scopes.entry(),
            });
            self.keep(e);
            self.scopes.leave();
        } else {
            self.keep(e);
        }
    }

    pub fn push(&mut self, e: Event<L>) {
        self.work.events += 1;
        if self.on {
            self.keep(e);
        }
    }

    /// [`Sink::push`], for an event of a batch: its first, or with `joined` one after it,
    /// which happened as one event of the rules with the first ([`Tag::together`]). It
    /// costs a sink that is off no branch a push does not, and it never asks `joined`.
    #[inline]
    pub fn push_joined(&mut self, e: Event<L>, joined: impl FnOnce() -> bool) {
        self.work.events += 1;
        if self.on {
            self.keep_batched(e, joined());
        }
    }
}
