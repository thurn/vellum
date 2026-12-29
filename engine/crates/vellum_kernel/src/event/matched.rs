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

use super::{DoorChange, Event, EventKind, Reason, Recipient};
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::object::ObjectRef;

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
    },
    Damage {
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        combat: bool,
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
    /// `discarder` discarded `object` because of a spell or ability an opponent of theirs controls:
    /// only from the rules, in a game where something listens for it.
    DiscardedByOpponent {
        object: ObjectRef<L>,
        discarder: Seat,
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
        /// Whether the block was declared. A creature put onto the battlefield blocking never
        /// "blocked", though the attacker becomes blocked by it (see CR 509.3d, see CR 509.4).
        declared: bool,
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
    },
    /// Damage seen from its recipient: `source` dealt `amount` to `to`. For a noncombat
    /// event it is one source's damage to one recipient, the payload of
    /// [`MatchedEvent::Damage`]. For the combat damage of a step it is either that, for a
    /// trigger that counts each source, or the total `to` was dealt in the step, with the
    /// first source that dealt it, for a trigger that counts each recipient. It is never
    /// what [`Event::matched`] returns: the rules build it from a damage event, only in a game
    /// where something listens for it.
    DealtDamage {
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        combat: bool,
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
    /// `player` lost the game and is about to leave it (see CR 800.4a): only from the rules.
    PlayerLost {
        player: Seat,
    },
    /// `source` dealt `amount` damage in all at one time, to every recipient: only from the
    /// rules, once a combat damage step or an instruction has dealt its damage. Of a stack of
    /// tokens, what each token dealt. `permanents` are those dealt some of it.
    DealtTotal {
        source: ObjectRef<L>,
        amount: L::Count,
        combat: bool,
        permanents: Bitboard<L::Slot>,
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
        result: u8,
        natural: u8,
        source: Option<ObjectRef<L>>,
        leads: bool,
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
            Self::Targeted { .. } | Self::PlayerTargeted { .. } | Self::PutOntoStack { .. } => {
                EventKind::Targeted
            }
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
            Self::LifeLostExactly { .. } => EventKind::LifeLostExactly,
            Self::PlayerLost { .. } => EventKind::PlayerLost,
            Self::CountersPut { .. } | Self::CountersPutOnPlayer { .. } => EventKind::CountersPut,
            Self::CountersGotten { .. } => EventKind::PlayerCounters,
            Self::Cycled { .. } => EventKind::Cycled,
            Self::Crime { .. } => EventKind::Crime,
            Self::RingTempted { .. } => EventKind::RingTempted,
            Self::DieRolled { .. } => EventKind::DieRolled,
            Self::CoinFlip { .. } => EventKind::FlipWon,
            Self::Copied { .. } => EventKind::SpellCopied,
            Self::Acted { .. } | Self::MillsBatch { .. } => EventKind::Acted,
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
            Self::ExcessDamage { .. } => EventKind::ExcessDamage,
            Self::UntappedInStep { .. } => EventKind::UntappedInStep,
            Self::BecomesPlotted { .. } => EventKind::BecomesPlotted,
            Self::FinalSagaChapter { .. } => EventKind::FinalSagaChapter,
            Self::PhasesIn { .. } => EventKind::PhasesIn,
            Self::BecomesRenowned { .. } => EventKind::BecomesRenowned,
            Self::Fights { .. } => EventKind::Fights,
        }
    }
}

impl<L: Layout> Event<L> {
    /// Classifies this event for trigger matching, returning `None` if no trigger listens to it.
    ///
    /// A card discarded into a graveyard is classified as [`MatchedEvent::Discard`] here and is
    /// also matched as [`MatchedEvent::PutIntoGraveyard`] via [`Self::as_put_into_graveyard`]. A
    /// card leaving a graveyard is matched before it moves, not through this method.
    #[inline]
    #[allow(clippy::too_many_lines)]
    pub fn matched(&self) -> Option<MatchedEvent<L>> {
        Some(match self {
            &Event::ZoneChange {
                object,
                to: Zone::Battlefield,
                from,
                reason,
                multiplicity,
                ..
            } => MatchedEvent::Enters {
                from,
                object,
                reason,
                multiplicity,
            },
            &Event::ZoneChange {
                object,
                reason: Reason::Discard | Reason::RandomDiscard,
                multiplicity,
                ..
            } => MatchedEvent::Discard {
                object,
                multiplicity,
            },
            &Event::ZoneChange {
                object,
                from,
                to: Zone::Graveyard,
                multiplicity,
                ..
            } => MatchedEvent::PutIntoGraveyard {
                object,
                from,
                multiplicity,
            },
            &Event::Attack { player, attackers } => MatchedEvent::Attack { player, attackers },
            &Event::Block { blocker, .. } => MatchedEvent::Block { blocker },
            &Event::Damage {
                source,
                to,
                amount,
                combat,
            } => MatchedEvent::Damage {
                source,
                to,
                amount,
                combat,
            },
            &Event::StepBegins { step, active, .. } => MatchedEvent::Step { step, active },
            &Event::TokensCreated { controller, tokens } => {
                MatchedEvent::Tokens { controller, tokens }
            }
            &Event::Cast {
                spell,
                controller,
                costs,
                from,
                replicates,
                ..
            } => MatchedEvent::Cast {
                spell,
                controller,
                costs,
                from,
                replicates,
            },
            &Event::Draw { player, cards } => MatchedEvent::Draw { player, cards },
            &Event::Targeted {
                object,
                controller,
                spell,
                place,
            } => MatchedEvent::Targeted {
                object,
                controller,
                spell,
                place,
            },
            &Event::Mutated { object, controller } => MatchedEvent::Mutated { object, controller },
            &Event::TurnedFaceUp { object, by } => MatchedEvent::TurnedFaceUp { object, by },
            &Event::Transformed { object } => MatchedEvent::Transformed { object },
            &Event::DoorChanged {
                object,
                player,
                door,
                change: change @ (DoorChange::Unlocked | DoorChange::FullyUnlocked),
            } => MatchedEvent::DoorUnlocked {
                object,
                player,
                door,
                fully: change == DoorChange::FullyUnlocked,
            },
            &Event::ClassLevel { object, level } => MatchedEvent::ClassLevel { object, level },
            &Event::BecomesMonstrous { object, count } => {
                MatchedEvent::BecomesMonstrous { object, count }
            }
            &Event::DesignationTaken {
                player,
                designation,
            } => MatchedEvent::DesignationTaken {
                player,
                designation,
            },
            &Event::CombatDamageBatch {
                controller,
                player,
                battle,
                sources,
            } => MatchedEvent::CombatDamageBatch {
                controller,
                player,
                battle,
                sources,
            },
            &Event::Blocked {
                attacker,
                blocker,
                first_for_attacker,
                first_for_blocker,
                declared,
            } => MatchedEvent::Blocked {
                attacker,
                blocker,
                first_for_attacker,
                first_for_blocker,
                declared,
            },
            &Event::Unblocked { attacker } => MatchedEvent::Unblocked { attacker },
            &Event::CountersRemoved {
                object,
                kind,
                amount,
            } => MatchedEvent::CountersRemoved {
                object,
                kind,
                amount,
            },
            &Event::Cycled { player, card, x } => MatchedEvent::Cycled { player, card, x },
            &Event::BecomesPlotted { card } => MatchedEvent::BecomesPlotted { card },
            &Event::Crime { player } => MatchedEvent::Crime { player },
            &Event::RingTempted { player, bearer } => MatchedEvent::RingTempted { player, bearer },
            &Event::SpellCopied { copy, controller } => MatchedEvent::Copied {
                spell: copy,
                controller,
                cast: false,
                copies: L::Count::ONE,
            },
            Event::DoorChanged {
                change: DoorChange::Locked,
                ..
            }
            | Event::ZoneChange { .. }
            | Event::DrawCard { .. }
            | Event::Scry { .. }
            | Event::Surveil { .. }
            | Event::TopOrBottom { .. }
            | Event::ValueChosen { .. }
            | Event::Voted { .. }
            | Event::PermanentAffected { .. }
            | Event::SpeedChanged { .. }
            | Event::Attached { .. }
            | Event::LibraryShuffled { .. }
            | Event::LibraryCardPlacedOnTop { .. }
            | Event::Reveal { .. }
            | Event::LookedAt(_)
            | Event::LifeGain { .. }
            | Event::LifeLoss { .. }
            | Event::CountersAdded { .. }
            | Event::PlayerCounters { .. }
            | Event::Tap { .. }
            | Event::Untap { .. }
            | Event::Mana { .. }
            | Event::ManaTapPayment { .. }
            | Event::ResolutionPayment { .. }
            | Event::AbilityFinished
            | Event::GameRestarted
            | Event::TokenStackSplit { .. }
            | Event::StackArrival { .. }
            | Event::StackDeparture { .. }
            | Event::Ability { .. }
            | Event::TurnPlanChanged(_)
            | Event::GainControl { .. }
            | Event::CoinFlip { .. }
            | Event::DieRolled { .. }
            | Event::Lose { .. }
            | Event::LeftGame { .. }
            | Event::Win { .. } => return None,
        })
    }

    /// Classifies the events [`Self::matched`] returns `None` for that a trigger may still
    /// listen to ([`super::Listens::SECONDARY`]): a permanent tapping or untapping, a player gaining
    /// life, counters put on an object, a player getting counters, a player rolling a die and a player
    /// winning a coin flip. Out of line, as the trigger matcher asks it only in a game whose cards listen to one of those kinds.
    #[cold]
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per kind of event.
    pub fn matched_secondary(&self) -> Option<MatchedEvent<L>> {
        Some(match *self {
            Event::Tap { object, by } => MatchedEvent::Tapped { object, by },
            Event::Untap { object } => MatchedEvent::Untapped { object },
            Event::LifeGain { player, amount } => MatchedEvent::LifeGained {
                player,
                amount,
                events: L::Count::ONE,
                first: false,
                spell: None,
            },
            Event::LifeLoss { player, amount } => MatchedEvent::LifeLost { player, amount },
            // A payment adds nothing, and so is no event of getting counters.
            Event::PlayerCounters {
                player,
                kind,
                added,
                ..
            } if !added.is_zero() => MatchedEvent::CountersGotten {
                player,
                kind,
                amount: added,
            },
            Event::CountersAdded {
                object,
                kind,
                amount,
                by,
                ..
            } => MatchedEvent::CountersPut {
                object,
                kind,
                count: amount,
                by,
            },
            Event::CoinFlip {
                player,
                won,
                source,
            } => MatchedEvent::CoinFlip {
                player,
                won,
                source,
            },
            Event::DieRolled {
                player,
                sides,
                result,
                natural,
                source,
                leads,
            } => MatchedEvent::DieRolled {
                player,
                sides,
                result,
                natural,
                source,
                leads,
            },
            Event::ZoneChange { .. }
            | Event::Damage { .. }
            | Event::Draw { .. }
            | Event::DrawCard { .. }
            | Event::Scry { .. }
            | Event::Surveil { .. }
            | Event::TopOrBottom { .. }
            | Event::ValueChosen { .. }
            | Event::Voted { .. }
            | Event::PermanentAffected { .. }
            | Event::SpeedChanged { .. }
            | Event::Attached { .. }
            | Event::LibraryShuffled { .. }
            | Event::Reveal { .. }
            | Event::LookedAt(_)
            | Event::PlayerCounters { .. }
            | Event::CountersRemoved { .. }
            | Event::Mana { .. }
            | Event::ManaTapPayment { .. }
            | Event::ResolutionPayment { .. }
            | Event::AbilityFinished
            | Event::TokenStackSplit { .. }
            | Event::StackArrival { .. }
            | Event::StackDeparture { .. }
            | Event::TokensCreated { .. }
            | Event::Cast { .. }
            | Event::Ability { .. }
            | Event::Attack { .. }
            | Event::Block { .. }
            | Event::StepBegins { .. }
            | Event::TurnPlanChanged(_)
            | Event::GainControl { .. }
            | Event::Lose { .. }
            | Event::LeftGame { .. }
            | Event::Targeted { .. }
            | Event::Win { .. }
            | Event::Mutated { .. }
            | Event::TurnedFaceUp { .. }
            | Event::Transformed { .. }
            | Event::DoorChanged { .. }
            | Event::ClassLevel { .. }
            | Event::BecomesMonstrous { .. }
            | Event::BecomesPlotted { .. }
            | Event::DesignationTaken { .. }
            | Event::CombatDamageBatch { .. }
            | Event::GameRestarted
            | Event::LibraryCardPlacedOnTop { .. }
            | Event::Blocked { .. }
            | Event::Unblocked { .. }
            | Event::Cycled { .. }
            | Event::Crime { .. }
            | Event::RingTempted { .. }
            | Event::SpellCopied { .. } => return None,
        })
    }

    /// A spell cast ([`Event::Cast`]) as [`MatchedEvent::Copied`] with `cast` set, for a
    /// trigger on a spell cast or copied, which [`Self::matched`] classified as
    /// [`MatchedEvent::Cast`] first.
    #[inline]
    pub const fn as_cast_or_copy(&self) -> Option<MatchedEvent<L>> {
        if let Event::Cast {
            spell, controller, ..
        } = *self
        {
            Some(MatchedEvent::Copied {
                spell,
                controller,
                cast: true,
                copies: L::Count::ONE,
            })
        } else {
            None
        }
    }

    /// A damage event as its recipient sees it, [`MatchedEvent::DealtDamage`], for the
    /// triggers [`Self::matched`] does not classify it for.
    #[inline]
    pub const fn as_dealt_damage(&self) -> Option<MatchedEvent<L>> {
        if let Event::Damage {
            source,
            to,
            amount,
            combat,
        } = *self
        {
            Some(MatchedEvent::DealtDamage {
                source,
                to,
                amount,
                combat,
            })
        } else {
            None
        }
    }

    /// Classifies a zone change into a graveyard as [`MatchedEvent::PutIntoGraveyard`], even when
    /// [`Self::matched`] classified it as [`MatchedEvent::Discard`] first.
    #[inline]
    pub const fn as_put_into_graveyard(&self) -> Option<MatchedEvent<L>> {
        if let Event::ZoneChange {
            object,
            from,
            to: Zone::Graveyard,
            multiplicity,
            ..
        } = *self
        {
            Some(MatchedEvent::PutIntoGraveyard {
                object,
                from,
                multiplicity,
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
