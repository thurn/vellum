//! Typed view of an [`Event`] paired with its [`EventKind`].
//!
//! [`Event::matched`] classifies an [`Event`] once and exposes only the fields valid for that
//! [`EventKind`]. A `ZoneChange` becomes [`MatchedEvent::Enters`], [`MatchedEvent::Discard`],
//! [`MatchedEvent::PutIntoGraveyard`] or [`MatchedEvent::LeavesGraveyard`] only when its
//! destination, origin or reason establishes that kind, so the trigger matcher cannot match an
//! enters or discard trigger against the wrong kind of zone change.
//!
//! Implements: none. Classifies events for trigger matching.

use vellum_card::{Act, Castings, CounterKind, Door, PlayerDesignation, TurnStep, Zone};

use super::{BlockMade, Dealers, Event, EventKind, Reason, Recipient};
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::ObjectRef;

mod from_event;

// An event is as large as its largest variant. Every event raised is copied through the
// queues of triggers, so a new variant fits within today's largest instead of growing them.
// The pin sits here because `event.rs` is at the line limit.
const _: () = assert!(size_of::<Event<crate::layout::Small>>() == 56);

/// An [`Event`] classified by the [`EventKind`] it is matched as, carrying the fields that kind's
/// trigger matcher reads.
#[derive(Clone, Copy, Debug)]
pub enum MatchedEvent<L: Layout> {
    Enters {
        from: Zone,
        object: ObjectRef<L>,
        reason: Reason,
        multiplicity: L::Multiplicity,
    },
    Attack {
        player: Seat,
        attackers: Bitboard<L::Slot>,
    },
    Block {
        blocker: ObjectRef<L>,
        /// How the creature came to block.
        block: BlockMade<L>,
    },
    Damage {
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        excess: L::Count,
        combat: bool,
        dealers: Dealers<L>,
    },
    Step {
        step: TurnStep,
        active: Seat,
    },
    Tokens {
        controller: Seat,
        tokens: Bitboard<L::Slot>,
    },
    Cast {
        spell: ObjectRef<L>,
        controller: Seat,
        costs: Castings,
        from: Zone,
        replicates: L::Count,
    },
    Discard {
        object: ObjectRef<L>,
        multiplicity: L::Multiplicity,
    },
    /// `discarder` discarded `object` because of a spell or ability that `opponent`, one of their
    /// opponents, controls: only from the rules, in a game where something listens for it.
    DiscardedByOpponent {
        object: ObjectRef<L>,
        discarder: Seat,
        opponent: Seat,
    },
    /// `player` discarded `cards` together, each where the discard put it. `by` controls the
    /// resolving spell or ability that caused it, if one did ([`crate::event::Sink::moved_by`]).
    DiscardBatch {
        player: Seat,
        by: Option<Seat>,
        cards: Bitboard<L::Slot>,
    },
    PutIntoGraveyard {
        object: ObjectRef<L>,
        from: Zone,
        multiplicity: L::Multiplicity,
    },
    LeavesGraveyard {
        object: ObjectRef<L>,
        to: Zone,
        multiplicity: L::Multiplicity,
        /// The face it shows if it goes to the battlefield, and the player other than its owner
        /// who then controls it.
        face: vellum_card::FaceIx,
        under: Option<Seat>,
    },
    Draw {
        player: Seat,
        cards: L::Count,
    },
    Targeted {
        object: ObjectRef<L>,
        controller: Seat,
        spell: Option<ObjectRef<L>>,
        place: L::Index,
    },
    /// `player` became a target of a spell or ability `controller` controls: `spell` and `place`
    /// say which, as in [`MatchedEvent::Targeted`]. Only from the rules, in a game with an ability
    /// that listens for it ([`crate::Capability::WatchesPlayersTargeted`]).
    PlayerTargeted {
        player: Seat,
        controller: Seat,
        spell: Option<ObjectRef<L>>,
        place: L::Index,
    },
    /// `controller`'s spell or ability was put onto the stack and its targets are chosen: `spell`
    /// and `place` say which, as in [`MatchedEvent::Targeted`]. Only from the rules, in a game with
    /// an ability that listens for it ([`crate::Capability::WatchesStack`]).
    PutOntoStack {
        controller: Seat,
        spell: Option<ObjectRef<L>>,
        place: L::Index,
    },
    /// `player` chose one or more targets for a spell or ability, or new ones: `spell` and `place`
    /// say which, as in [`MatchedEvent::Targeted`]. It triggers no ability of the permanents in
    /// `silent`. Only from the rules, in a game with an ability that listens for it or for
    /// [`MatchedEvent::PutOntoStack`] ([`crate::Capability::WatchesStack`]).
    TargetsChosen {
        player: Seat,
        spell: Option<ObjectRef<L>>,
        place: L::Index,
        silent: Bitboard<L::Slot>,
    },
    Mutated {
        object: ObjectRef<L>,
        controller: Seat,
    },
    TurnedFaceUp {
        object: ObjectRef<L>,
        by: Seat,
    },
    /// `object` transformed ([`Event::Transformed`]). Matched as its own kind, and against
    /// the "enters or transforms into" abilities indexed under entries.
    Transformed {
        object: ObjectRef<L>,
    },
    /// `player` unlocked the door `door` of the Room `object` ([`Event::DoorChanged`]), and with
    /// `fully` the Room had its other door unlocked already.
    DoorUnlocked {
        object: ObjectRef<L>,
        player: Seat,
        door: Door,
        fully: bool,
    },
    ClassLevel {
        object: ObjectRef<L>,
        level: u8,
    },
    BecomesMonstrous {
        object: ObjectRef<L>,
        count: L::Count,
    },
    DesignationTaken {
        player: Seat,
        designation: PlayerDesignation,
    },
    CombatDamageBatch {
        controller: Seat,
        player: Seat,
        battle: bool,
        sources: Bitboard<L::Slot>,
    },
    CombatDamageToPlayersTogether {
        sources: Bitboard<L::Slot>,
    },
    Blocked {
        attacker: ObjectRef<L>,
        blocker: ObjectRef<L>,
        first_for_attacker: bool,
        first_for_blocker: bool,
        /// How the creature came to block.
        block: BlockMade<L>,
    },
    Unblocked {
        attacker: ObjectRef<L>,
    },
    /// `amount` counters of `kind` were removed from `object`. How many are left is read from
    /// the state, which the removal has already changed as the event is matched.
    CountersRemoved {
        object: ObjectRef<L>,
        kind: CounterKind,
        amount: L::Count,
        by: Option<Seat>,
    },
    /// Damage seen from its recipient: `source` dealt `amount` to `to`. For a noncombat
    /// event it is one source's damage to one recipient, the payload of
    /// [`MatchedEvent::Damage`]. For the combat damage of a step it is either that, for a
    /// trigger that counts each source, or the total `to` was dealt in the step, with the
    /// first source that dealt it, for a trigger that counts each recipient: `dealers` is then
    /// [`Dealers::ONE`]. It is never
    /// what [`Event::matched`] returns: the rules build it from a damage event, only in a game
    /// where something listens for it.
    DealtDamage {
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        combat: bool,
        dealers: Dealers<L>,
    },
    /// `object` became tapped ([`Event::Tap`]): from [`Event::matched_secondary`] only.
    /// `by` is the player who tapped it, or `None` for its controller.
    Tapped {
        object: ObjectRef<L>,
        by: Option<Seat>,
    },
    /// `object` became untapped ([`Event::Untap`]): from [`Event::matched_secondary`] only.
    Untapped {
        object: ObjectRef<L>,
    },
    /// `player` gained `amount` life ([`Event::LifeGain`]): from [`Event::matched_secondary`],
    /// as one life gain event, and from the rules for the lifelink of a token stack, as
    /// `events` separate life gain events of equal size that happened at once (see CR 702.15e).
    /// `first` says the player had gained no life earlier this turn, for "whenever you gain
    /// life for the first time each turn": only the rules, which keep that, set it. They set
    /// `spell` too, the resolving spell that caused the gain, if one did.
    LifeGained {
        player: Seat,
        amount: L::Life,
        events: L::Count,
        first: bool,
        spell: Option<ObjectRef<L>>,
    },
    /// `player` lost `amount` life: from [`Event::matched_secondary`] for an
    /// [`Event::LifeLoss`], and from the rules for life lost to damage.
    LifeLost {
        player: Seat,
        amount: L::Life,
    },
    /// `player` lost `amount` life in all in the event in progress, in which others may have lost
    /// some too: only from the rules, for an ability that asks who lost exactly so much.
    LifeLostExactly {
        player: Seat,
        amount: L::Life,
    },
    /// A spell or ability that `by` controls caused `player` to lose `amount` life as it resolved,
    /// not by dealing damage: only from the rules, beside the loss itself.
    LifeLostToEffect {
        player: Seat,
        amount: L::Life,
        by: Seat,
    },
    /// `player` lost the game and is about to leave it (see CR 800.4a): only from the rules.
    PlayerLost {
        player: Seat,
    },
    /// `source` dealt `amount` damage in all at one time, to every recipient: only from the
    /// rules, once a combat damage step or an instruction has dealt its damage. Of a stack of
    /// tokens, what each token dealt. `permanents` are those dealt some of it, and bit `n` of
    /// `shares` says that some permanent or player was dealt exactly `n`, from 1 to 63.
    /// `tokens` of a stack each dealt so much, or 1 for any other source.
    DealtTotal {
        source: ObjectRef<L>,
        amount: L::Count,
        combat: bool,
        hit_player: bool,
        permanents: Bitboard<L::Slot>,
        shares: u64,
        tokens: u64,
    },
    /// `player` got `amount` counters of `kind` ([`Event::PlayerCounters`]): from
    /// [`Event::matched_secondary`] only.
    CountersGotten {
        player: Seat,
        kind: CounterKind,
        amount: L::Count,
    },
    /// `count` counters of `kind` were put on `object` by the player `by`, or its controller
    /// with `None` ([`Event::CountersAdded`]): from
    /// [`Event::matched_secondary`] only.
    CountersPut {
        object: ObjectRef<L>,
        kind: CounterKind,
        count: L::Count,
        by: Option<Seat>,
    },
    /// The player `by` put `count` counters, of whatever kinds, on `player` at one time: only
    /// from the rules, in a game with an ability that listens for counters put.
    CountersPutOnPlayer {
        player: Seat,
        count: L::Count,
        by: Seat,
    },
    /// `player` cycled `card`, paying `x` for X ([`Event::Cycled`]).
    Cycled {
        player: Seat,
        card: ObjectRef<L>,
        x: L::Count,
    },
    /// `player` committed a crime ([`Event::Crime`]).
    Crime {
        player: Seat,
    },
    /// The Ring tempted `player` ([`Event::RingTempted`]).
    RingTempted {
        player: Seat,
        bearer: Option<ObjectRef<L>>,
    },
    /// `player` won or lost a coin flip ([`Event::CoinFlip`]).
    CoinFlip {
        player: Seat,
        won: bool,
        source: ObjectRef<L>,
    },
    /// `player` rolled a die ([`Event::DieRolled`]).
    DieRolled {
        player: Seat,
        sides: u8,
        result: i64,
        natural: u8,
        source: Option<ObjectRef<L>>,
        leads: bool,
    },
    /// `player` finished one roll of one or more dice, each its own [`Self::DieRolled`]. `total` is
    /// what the dice they kept came to, with any modifiers.
    DiceKept {
        player: Seat,
        total: L::Count,
    },
    /// `spell`, which `controller` controls, was cast (`cast`, from
    /// [`Event::as_cast_or_copy`]) or is a copy of a spell put on the stack
    /// ([`Event::SpellCopied`]), for a trigger on either ("whenever you cast or copy"). A
    /// batched stack entry in `Large` stands for `copies` alike copies, each its own event;
    /// a spell cast and every other copy is one.
    Copied {
        spell: ObjectRef<L>,
        controller: Seat,
        cast: bool,
        copies: L::Count,
    },
    /// `player` performed `act`, which no [`Event`] says: the rules raise it where the act
    /// happens, in a game whose cards listen for acts. `by` is the creature that crewed or
    /// saddled, `object` the Vehicle or Mount crewed or saddled, and `before` and `after` the
    /// mana `player` had spent to cast spells this turn before and after an expend's payment.
    Acted {
        act: Act,
        player: Seat,
        by: Option<ObjectRef<L>>,
        object: Option<ObjectRef<L>>,
        before: L::Count,
        after: L::Count,
        amount: L::Count,
    },
    /// `player` tapped `object` for mana and the mana ability resolved and produced mana
    /// (see CR 106.12a): raised directly by the mana rules behind `EventKind::TappedForMana`.
    TappedForMana {
        /// The kinds of mana the ability produced, a bit for each.
        kinds: u8,
        object: ObjectRef<L>,
        player: Seat,
    },
    /// A mana ability of `object`, a permanent, resolved and produced `amount` mana: raised
    /// directly by the mana rules behind [`EventKind::ManaAbilityResolved`].
    ManaAbilityResolved {
        object: ObjectRef<L>,
        amount: L::Count,
    },
    /// `object`, a permanent, came under the control of `to`, having been under that of `from`
    /// (see CR 613.1b): raised by the rules behind [`EventKind::ControlChanged`], from the
    /// controllers the layer results give.
    ControlChanged {
        object: ObjectRef<L>,
        from: Seat,
        to: Seat,
    },
    /// A permanent becomes attached to `host` (see CR 701.3a) or comes off it (see CR 701.3d).
    /// The latter is matched before either object changes (see CR 603.10c).
    Attachment {
        attaching: bool,
        attachment: ObjectRef<L>,
        host: ObjectRef<L>,
    },
    /// `player` played `object`, a land or a spell, from the zone `from` (see CR 701.18b): from
    /// [`Event::as_played`] only. A land's player is the permanent's controller, which the
    /// event does not say.
    Played {
        object: ObjectRef<L>,
        player: Option<Seat>,
        from: Zone,
    },
    /// `object` became tapped, alone or as one of several at once: only from the rules, which
    /// build it from a tap in a game with a "one or more ... become tapped" ability.
    TappedTogether {
        object: ObjectRef<L>,
    },
    /// The permanent `object` was dealt `amount` excess damage, alone or as one of several at once,
    /// `combat` damage or not: only from the rules, in a game where something listens for it.
    ExcessDamage {
        object: ObjectRef<L>,
        amount: L::Count,
        combat: bool,
    },
    /// One effect prevented `amount` of the damage that would have been dealt to `player` at one time
    /// (see CR 615.13): only from the rules, in a game where something listens for it.
    DamagePrevented {
        player: Seat,
        amount: L::Count,
    },
    /// `player` untapped `permanents` together in their untap step (see CR 502.3): only from
    /// the rules, in a game where something listens for it.
    UntappedInStep {
        player: Seat,
        permanents: Bitboard<L::Slot>,
    },
    /// `card`, in exile, became plotted ([`Event::BecomesPlotted`]).
    BecomesPlotted {
        card: ObjectRef<L>,
    },
    /// The final chapter ability of `saga`, controlled by `controller`, finished resolving
    /// (see CR 715.2d): only from the rules, in a game where something listens for it.
    FinalSagaChapter {
        saga: ObjectRef<L>,
        controller: Seat,
    },
    /// `object` phased in (see [CR 702.26c]): only from the rules, in a game where something
    /// listens for it. It is no zone change (see [CR 702.26d]).
    ///
    /// [CR 702.26c]: https://yawgatog.com/resources/magic-rules/#R70226c
    /// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
    PhasesIn {
        object: ObjectRef<L>,
    },
    /// `permanents` are about to phase out together, those attached to one of them included (see
    /// [CR 702.26g]): only from the rules, in a game where something listens for it. It is matched
    /// before they do (see [CR 603.10b]): "Abilities that trigger when a permanent phases out look
    /// back in time."
    ///
    /// [CR 603.10b]: https://yawgatog.com/resources/magic-rules/#R60310b
    /// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
    PhasesOut {
        permanents: Bitboard<L::Slot>,
    },
    /// `object` was not renowned and is now (see CR 702.112b): only from the rules, in a game
    /// where something listens for it.
    BecomesRenowned {
        object: ObjectRef<L>,
    },
    /// `object` fought (see CR 701.14a): only from the rules, once for each creature of the fight,
    /// in a game where something listens for it.
    Fights {
        object: ObjectRef<L>,
    },
    /// `player` milled at least one card in this instruction (see CR 701.17).
    MillsBatch {
        player: Seat,
    },
    /// Players finished voting (see CR 701.38), and `votes` is the group that holds how they
    /// voted ([`crate::State::carry_votes`]).
    VotingFinished {
        votes: L::Index,
    },
    /// `player` opened the Attraction `object`, which entered the battlefield (see CR 701.51c):
    /// only from the rules, in a game where something listens for it.
    OpenedAttraction {
        object: ObjectRef<L>,
        player: Seat,
    },
    /// `player` rolled `result` to visit their Attractions, a number lit up on `object`, which
    /// they control (see CR 701.52a): only from the rules.
    Visited {
        object: ObjectRef<L>,
        player: Seat,
        result: u8,
    },
    /// `player` rolled a die to visit their Attractions, and `result` is its final result, or 0 if
    /// that is less (see CR 701.52a): only from the rules, once for each such roll.
    VisitRoll {
        player: Seat,
        result: L::Count,
    },
    /// `player` performed the actions of the prize of the Attraction `object` (see CR 702.159b),
    /// which may have left the battlefield as one of them: only from the rules.
    ClaimedPrize {
        object: ObjectRef<L>,
        player: Seat,
    },
}

impl<L: Layout> MatchedEvent<L> {
    /// The [`EventKind`] this event is matched as.
    #[inline]
    pub const fn kind(&self) -> EventKind {
        match self {
            Self::Enters { .. } => EventKind::Enters,
            Self::Attack { .. } => EventKind::Attack,
            Self::Block { .. } => EventKind::Block,
            Self::Damage { .. } => EventKind::Damage,
            Self::Step { .. } => EventKind::Step,
            Self::Tokens { .. } => EventKind::Tokens,
            Self::Cast { .. } => EventKind::Cast,
            Self::Discard { .. } => EventKind::Discard,
            Self::DiscardedByOpponent { .. } => EventKind::DiscardedByOpponent,
            Self::DiscardBatch { .. } => EventKind::DiscardBatch,
            Self::PutIntoGraveyard { .. } => EventKind::PutIntoGraveyard,
            Self::LeavesGraveyard { .. } => EventKind::LeavesGraveyard,
            Self::Draw { .. } => EventKind::Draw,
            Self::Targeted { .. }
            | Self::PlayerTargeted { .. }
            | Self::PutOntoStack { .. }
            | Self::TargetsChosen { .. } => EventKind::Targeted,
            Self::Mutated { .. } => EventKind::Mutated,
            Self::TurnedFaceUp { .. } => EventKind::TurnedFaceUp,
            Self::Transformed { .. } => EventKind::Transformed,
            Self::DoorUnlocked { .. } => EventKind::DoorUnlocked,
            Self::ClassLevel { .. } => EventKind::ClassLevel,
            Self::BecomesMonstrous { .. } => EventKind::BecomesMonstrous,
            Self::DesignationTaken { .. } => EventKind::DesignationTaken,
            Self::CombatDamageBatch { .. } | Self::CombatDamageToPlayersTogether { .. } => {
                EventKind::CombatDamageBatch
            }
            Self::Blocked { .. } | Self::Unblocked { .. } => EventKind::Blocked,
            Self::CountersRemoved { .. } => EventKind::CountersRemoved,
            Self::DealtDamage { .. } => EventKind::DealtDamage,
            Self::Tapped { .. } => EventKind::Tapped,
            Self::Untapped { .. } => EventKind::Untapped,
            Self::LifeGained { .. } => EventKind::LifeGained,
            Self::LifeLost { .. } => EventKind::LifeLost,
            Self::LifeLostExactly { .. } | Self::LifeLostToEffect { .. } => {
                EventKind::LifeLostExactly
            }
            Self::PlayerLost { .. } => EventKind::PlayerLost,
            Self::CountersPut { .. } | Self::CountersPutOnPlayer { .. } => EventKind::CountersPut,
            Self::CountersGotten { .. } => EventKind::PlayerCounters,
            Self::Cycled { .. } => EventKind::Cycled,
            Self::Crime { .. } => EventKind::Crime,
            Self::RingTempted { .. } => EventKind::RingTempted,
            Self::DieRolled { .. } | Self::DiceKept { .. } => EventKind::DieRolled,
            Self::CoinFlip { .. } => EventKind::FlipWon,
            Self::Copied { .. } => EventKind::SpellCopied,
            Self::Acted { .. }
            | Self::MillsBatch { .. }
            | Self::VotingFinished { .. }
            | Self::OpenedAttraction { .. }
            | Self::Visited { .. }
            | Self::VisitRoll { .. }
            | Self::ClaimedPrize { .. } => EventKind::Acted,
            Self::TappedForMana { .. } => EventKind::TappedForMana,
            Self::ManaAbilityResolved { .. } => EventKind::ManaAbilityResolved,
            Self::Played { .. } => EventKind::Played,
            Self::ControlChanged { .. } => EventKind::ControlChanged,
            Self::DealtTotal { .. } => EventKind::DealtTotal,
            Self::Attachment {
                attaching: true, ..
            } => EventKind::BecomesAttached,
            Self::Attachment {
                attaching: false, ..
            } => EventKind::BecomesUnattached,
            Self::TappedTogether { .. } => EventKind::TappedTogether,
            Self::ExcessDamage { .. } | Self::DamagePrevented { .. } => EventKind::ExcessDamage,
            Self::UntappedInStep { .. } => EventKind::UntappedInStep,
            Self::BecomesPlotted { .. } => EventKind::BecomesPlotted,
            Self::FinalSagaChapter { .. } => EventKind::FinalSagaChapter,
            Self::PhasesIn { .. } | Self::PhasesOut { .. } => EventKind::PhasesIn,
            Self::BecomesRenowned { .. } => EventKind::BecomesRenowned,
            Self::Fights { .. } => EventKind::Fights,
        }
    }
}

#[cfg(test)]
mod tests;
