//! The kinds of event that a card's abilities may react to, as typed 64-bit sets: what its
//! triggered abilities listen to ([`Listens`]) and what its static abilities replace
//! ([`Replaces`]).
//!
//! Implements: none. Indexes events by kind for trigger and replacement lookups.

use crate::layout::Layout;

use super::Event;

/// Why an object changed zones. Triggers and replacement effects read it ("dies", "is put
/// into a graveyard from anywhere", "is discarded").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    /// Played as a land (see CR 305.1).
    Play,
    /// Drawn (see CR 121.1).
    Draw,
    /// Discarded (see CR 701.9a).
    Discard,
    /// Discarded at random (see CR 701.9b).
    RandomDiscard,
    /// Destroyed (see CR 701.8a).
    Destroy,
    /// Sacrificed (see CR 701.21a).
    Sacrifice,
    /// A state-based action (see CR 704).
    StateBased,
    /// Exiled by an effect (see CR 701.13a).
    Exile,
    /// A token created on the battlefield (see CR 111.1).
    Created,
    /// Returned when an "until" exile ends (see CR 610.3).
    Return,
    /// Any other effect that puts an object into a zone.
    Effect,
    /// Put on the stack as it is cast (see CR 601.2a).
    Cast,
    /// Countered (see [CR 701.6a]).
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    Counter,
    /// A spell resolving or failing to: a permanent spell entering the battlefield, an
    /// instant or sorcery put into its owner's graveyard (see CR 608.2n and see CR 608.3).
    Resolve,
    /// Milled from the top of a library (see CR 701.17a).
    Mill,
    /// A revealed companion enters the game through its special action (see CR 702.139c).
    Companion,
    /// Put into a zone from a hidden choice (see CR 101.4a).
    HiddenPick,
    /// Exiled by being airbent (see CR 701.65a).
    Airbent,
    /// Exiled from the top of a library while discovering (see CR 701.57a).
    Discover,
}

vellum_card::bit_kinds! {
    /// A kind of event a triggered ability can listen to (§6.4). A card's [`Listens`] has one
    /// bit for each, so there may be up to 64.
    ///
    /// Each kind states its number, which is its bit, so its place in the list moves no other. A
    /// new kind takes the number after the highest one here.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #[repr(u8)]
    pub enum EventKind {
        Enters = 0,
        Attack = 1,
        Damage = 2,
        Step = 3,
        Tokens = 4,
        Cast = 5,
        Dies = 6,
        Discard = 7,
        Draw = 8,
        /// A permanent leaving the battlefield for any zone: matched, as "dies" is, before the
        /// permanents of the event move (see [CR 603.10a]).
        ///
        /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
        Leaves = 9,
        /// No event: a state trigger, matched as state-based actions are checked (see [CR 603.8]):
        /// "Some triggered abilities trigger when a game state ... is true, rather than triggering
        /// when an event occurs."
        ///
        /// [CR 603.8]: https://yawgatog.com/resources/magic-rules/#R6038
        State = 10,
        /// An object becoming the target of a spell or ability ([`crate::event::Event::Targeted`]),
        /// or a player ([`crate::event::MatchedEvent::PlayerTargeted`]).
        Targeted = 11,
        /// A mutating creature spell merging with a creature ([`crate::event::Event::Mutated`]).
        Mutated = 12,
        TurnedFaceUp = 13,
        /// Lore added to the source of a chapter ability, matched by the lore placement procedure.
        Chapter = 14,
        ClassLevel = 15,
        /// A permanent becoming monstrous ([`crate::event::Event::BecomesMonstrous`]).
        BecomesMonstrous = 16,
        Block = 17,
        /// A player taking a designation ([`crate::event::Event::DesignationTaken`]).
        DesignationTaken = 18,
        /// The creatures of one controller dealing combat damage to one player at once
        /// ([`crate::event::Event::CombatDamageBatch`]).
        CombatDamageBatch = 19,
        /// A card put into a graveyard, from any zone (`vellum_card`'s
        /// `TriggerEvent::PutIntoGraveyard`): matched after the move.
        PutIntoGraveyard = 20,
        /// A card leaving a graveyard for any zone (`vellum_card`'s `TriggerEvent::LeavesGraveyard`):
        /// matched, as "leaves the battlefield" is, before the cards of the event move (see
        /// [CR 603.10a]): "Some zone-change triggers look back in time. These are ... abilities
        /// that trigger when a card leaves a graveyard".
        ///
        /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
        LeavesGraveyard = 21,
        /// One blocking pair of a declaration of blockers ([`crate::event::Event::Blocked`]): an
        /// attacking creature becoming blocked by one creature, and that creature blocking it; or
        /// an attacking creature no blocker was declared for ([`crate::event::Event::Unblocked`]).
        /// Raised only in a game whose cards listen to it, after the declaration is complete.
        Blocked = 22,
        /// Counters of one kind removed from an object, in any zone
        /// ([`crate::event::Event::CountersRemoved`]), matched after the removal.
        CountersRemoved = 23,
        /// A permanent or player being dealt damage ([`crate::event::Event::Damage`]), from the
        /// side of what was dealt it. No ability is classified under it yet.
        DealtDamage = 24,
        /// A permanent becoming tapped ([`crate::event::Event::Tap`]).
        Tapped = 25,
        /// A permanent becoming untapped ([`crate::event::Event::Untap`]).
        Untapped = 26,
        /// A player gaining life ([`crate::event::Event::LifeGain`]). No ability is classified
        /// under it yet.
        LifeGained = 27,
        /// A player losing life: to an effect or by paying it ([`crate::event::Event::LifeLoss`]),
        /// or to damage, which the rules match as such once for each noncombat damage event and
        /// once for all the combat damage of a step.
        LifeLost = 28,
        /// A permanent being sacrificed: a zone change ([`crate::event::Event::ZoneChange`]) for
        /// [`Reason::Sacrifice`], matched before the permanent moves (see CR 603.10a). An exploit
        /// trigger is indexed under it too, though no zone change matches one.
        Sacrificed = 29,
        /// A player cycling a card, typecycling and landcycling included: an event to be raised
        /// as such an ability is activated, only in a game whose cards listen to it. No ability
        /// is classified under it yet.
        Cycled = 30,
        /// Counters put on an object ([`crate::event::Event::CountersAdded`]). No ability is
        /// classified under it yet.
        CountersPut = 31,
        /// A player committing a crime: an event to be raised once for each spell or ability
        /// whose targets include an opponent, a permanent an opponent controls or a card in an
        /// opponent's graveyard, only in a game whose cards listen to it. No ability is
        /// classified under it yet.
        Crime = 32,
        /// A copy of a spell put on the stack: an event to be raised only in a game whose cards
        /// listen to it. No ability is classified under it yet.
        SpellCopied = 33,
        /// A permanent transforming: an event to be raised only in a game whose cards listen to
        /// it. No ability is classified under it yet.
        Transformed = 34,
        /// The Ring tempting a player: an event to be raised only in a game whose cards listen
        /// to it. No ability is classified under it yet.
        RingTempted = 35,
        /// A player acting (scrying, surveilling, searching their own library, crewing, saddling,
        /// a permanent becoming crewed or saddled, day and night changing, expending): no
        /// [`crate::event::Event`] says it, so the rules match it where it happens
        /// ([`crate::event::MatchedEvent::Acted`]), only in a game whose cards listen to it.
        Acted = 36,
        /// A permanent's {T} mana ability resolving and producing mana: an event to be raised
        /// only in a game whose cards listen to it. No ability is classified under it yet.
        TappedForMana = 37,
        /// A player discarding one or more cards, once per player per instruction, cost payment
        /// or cleanup step: an event to be raised only in a game whose cards listen to it. No
        /// ability is classified under it yet.
        DiscardBatch = 38,
        /// A player playing a land or casting a spell, from any zone: a cast
        /// ([`crate::event::Event::Cast`]) or a land's entry for [`Reason::Play`], matched as
        /// such only in a game whose cards listen to it ([`crate::event::Event::as_played`]).
        Played = 39,
        /// All the damage one source deals at one time, to every recipient (see CR 510.2): no
        /// [`crate::event::Event`] says it, so the rules match it once the damage is dealt
        /// ([`crate::event::MatchedEvent::DealtTotal`]), only in a game whose cards listen to
        /// it.
        DealtTotal = 40,
        /// A player losing a game that goes on without them: the rules match it as that player is
        /// about to leave ([`crate::event::MatchedEvent::PlayerLost`]), only in a game whose cards
        /// listen to it.
        PlayerLost = 41,
        /// A permanent coming under the control of another player than before: no
        /// [`crate::event::Event`] says it, so the rules match it once the layer results show
        /// it ([`crate::event::MatchedEvent::ControlChanged`]), only in a game whose cards
        /// listen to it.
        ControlChanged = 42,
        /// Cards put into exile from libraries, graveyards or the battlefield (`vellum_card`'s
        /// `TriggerEvent::PutIntoExile`): matched, as "leaves the battlefield" is, before the
        /// cards of the event move (see CR 603.10a), and all of them together.
        PutIntoExile = 43,
        /// A door of a Room becoming unlocked ([`crate::event::Event::DoorChanged`]).
        DoorUnlocked = 44,
        /// An Aura or Equipment becoming attached to a permanent: the rules match it as an effect
        /// attaches it or as it enters attached
        /// ([`crate::event::MatchedEvent::Attachment`]), only in a game whose cards listen
        /// to it.
        BecomesAttached = 45,
        /// Permanents becoming tapped together, for an ability that says "one or more": matched
        /// as each becomes tapped ([`crate::event::MatchedEvent::TappedTogether`]), once for
        /// each ability ([`crate::fired_together`]).
        TappedTogether = 46,
        /// Permanents being dealt excess damage together, matched as each is
        /// ([`crate::event::MatchedEvent::ExcessDamage`]), once for each ability. Damage prevented
        /// to a player ([`crate::event::MatchedEvent::DamagePrevented`]) is matched as this kind too.
        ExcessDamage = 47,
        /// Permanents the active player untapped in their untap step, for an ability that says
        /// "one or more": all of them as one event
        /// ([`crate::event::MatchedEvent::UntappedInStep`]).
        UntappedInStep = 48,
        /// A player getting counters ([`crate::event::Event::PlayerCounters`] that added
        /// some). Paying counters is not one.
        PlayerCounters = 49,
        /// A card in exile becoming plotted ([`crate::event::Event::BecomesPlotted`]), raised only
        /// in a game whose cards listen to it.
        BecomesPlotted = 50,
        /// A permanent exiled while its controller activates a craft ability (`vellum_card`'s
        /// `TriggerEvent::ExiledToCraft`): matched, as "leaves the battlefield" is, before the
        /// permanent moves (see CR 603.10a).
        ExiledToCraft = 51,
        /// The final chapter ability of a Saga resolving ([`crate::event::MatchedEvent::FinalSagaChapter`]),
        /// raised only in a game whose cards listen to it.
        FinalSagaChapter = 52,
        /// A permanent phasing in ([`crate::event::MatchedEvent::PhasesIn`]), or permanents phasing
        /// out ([`crate::event::MatchedEvent::PhasesOut`]), raised only in a game whose cards listen
        /// to one of them.
        PhasesIn = 53,
        /// Players losing life together, for an ability that asks who lost exactly so much: matched
        /// as each player does ([`crate::event::MatchedEvent::LifeLostExactly`]), once for each
        /// ability ([`crate::fired_together`]).
        LifeLostExactly = 54,
        /// A mana ability of a permanent resolving, whether it was activated or triggered: no
        /// [`crate::event::Event`] says it, so the mana rules match it
        /// ([`crate::event::MatchedEvent::ManaAbilityResolved`]), only in a game whose cards
        /// listen to it.
        ManaAbilityResolved = 55,
        /// A player rolling one or more dice ([`crate::event::Event::DieRolled`]).
        DieRolled = 56,
        /// A player winning a coin flip ([`crate::event::Event::CoinFlip`]).
        FlipWon = 57,
        /// A card discarded because of a spell or ability an opponent of its discarder controls
        /// ([`crate::event::MatchedEvent::DiscardedByOpponent`]), matched beside
        /// [`EventKind::Discard`] only in a game whose cards listen to it.
        DiscardedByOpponent = 58,
        /// A permanent becoming renowned ([`crate::event::MatchedEvent::BecomesRenowned`]), raised
        /// only in a game whose cards listen to it.
        BecomesRenowned = 59,
        /// An attachment comes off a permanent, including when either leaves (see CR 701.3d).
        BecomesUnattached = 60,
        /// A creature that was in a fight ([`crate::event::MatchedEvent::Fights`]), raised only in a
        /// game whose cards listen to it.
        Fights = 61,
        /// A permanent destroyed, by anything or by a spell or ability an opponent controls (see
        /// CR 701.8), or put into a graveyard by one. The rules match each by its trigger event, before the
        /// permanent moves, only in a game whose cards listen to it.
        DestroyedByOpponent = 62,
        /// Cards put into a library or the command zone from another zone (`vellum_card`'s
        /// `TriggerEvent::PutIntoLibrary` and `TriggerEvent::PutIntoCommandZone`): matched after the
        /// move by the trigger event, only in a game whose cards listen to one of them.
        PutIntoLibrary = 63,
    }
    /// The kind's bit in a [`Listens`] mask.
    const fn bit(self) -> u64;
}

/// The [`EventKind`]s that a card's triggered abilities listen to, as one 64-bit mask, at
/// three levels: every card of the game ([`crate::GameTable::listens_any`]), the permanents
/// on the battlefield now ([`crate::State::listening`]) and the face of one card
/// ([`crate::Copiable::may_listen`]). A kind that no card listens to costs one AND.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Listens(u64);

impl Listens {
    pub const NONE: Listens = Listens(0);
    /// The kinds of event matched before a permanent leaves the battlefield: it dies, it
    /// leaves, and it is sacrificed (see CR 603.10a).
    pub const LEAVING: Listens = Listens(
        EventKind::Dies.bit()
            | EventKind::Leaves.bit()
            | EventKind::Sacrificed.bit()
            | EventKind::DestroyedByOpponent.bit(),
    );
    /// The kinds of event matched before any object of the event moves: those of
    /// [`Listens::LEAVING`], attachments coming off, a card leaving a graveyard, cards put
    /// into exile and a permanent exiled to craft.
    pub const LOOKING_BACK: Listens = Listens(
        Listens::LEAVING.0
            | EventKind::BecomesUnattached.bit()
            | EventKind::LeavesGraveyard.bit()
            | EventKind::PutIntoExile.bit()
            | EventKind::ExiledToCraft.bit(),
    );
    /// The kinds classified from events that [`Event::matched`] classifies as nothing, by
    /// [`Event::matched_secondary`]: the trigger matcher asks for them only in a game whose
    /// cards listen to one.
    pub const SECONDARY: Listens = Listens(
        EventKind::Tapped.bit()
            | EventKind::TappedTogether.bit()
            | EventKind::Untapped.bit()
            | EventKind::LifeGained.bit()
            | EventKind::LifeLost.bit()
            | EventKind::LifeLostExactly.bit()
            | EventKind::CountersPut.bit()
            | EventKind::PlayerCounters.bit()
            | EventKind::DieRolled.bit()
            | EventKind::FlipWon.bit(),
    );

    /// The kinds matched when a player loses life.
    pub const LIFE_LOST: Listens =
        Listens(EventKind::LifeLost.bit() | EventKind::LifeLostExactly.bit());

    /// The mask of one kind of event.
    #[inline]
    pub const fn event(kind: EventKind) -> Listens {
        Listens(kind.bit())
    }

    /// Whether it listens to events of `kind`.
    #[inline]
    pub const fn hears(self, kind: EventKind) -> bool {
        self.0 & Listens::event(kind).0 != 0
    }

    /// Whether it has any kind of `other`.
    #[inline]
    pub const fn intersects(self, other: Listens) -> bool {
        self.0 & other.0 != 0
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The kinds of this one that `other` has not.
    #[must_use]
    #[inline]
    pub const fn without(self, other: Listens) -> Listens {
        Listens(self.0 & !other.0)
    }

    /// The kinds of either, for a `const`.
    #[must_use]
    #[inline]
    pub const fn union(self, other: Listens) -> Listens {
        Listens(self.0 | other.0)
    }
}

impl std::ops::BitOr for Listens {
    type Output = Listens;

    #[inline]
    fn bitor(self, other: Listens) -> Listens {
        Listens(self.0 | other.0)
    }
}

impl std::ops::BitOr<EventKind> for Listens {
    type Output = Listens;

    #[inline]
    fn bitor(self, kind: EventKind) -> Listens {
        self | Listens::event(kind)
    }
}

impl std::ops::BitOrAssign for Listens {
    #[inline]
    fn bitor_assign(&mut self, other: Listens) {
        self.0 |= other.0;
    }
}

vellum_card::bit_kinds! {
    /// A kind of event that a static ability can replace (see [CR 614.1]): "Some continuous effects
    /// are replacement effects." A card's [`Replaces`] has one bit for each, so there may be up
    /// to 62; the last two bits are [`Replaces::PROTECTION`] and
    /// [`Replaces::PLAYER_RULE_CHANGE`].
    ///
    /// [CR 614.1]: https://yawgatog.com/resources/magic-rules/#R6141
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #[repr(u8)]
    pub enum ReplacementKind {
        /// Draws (`vellum_card`'s `Replaced::Draw`).
        Draw,
        /// Draws replaced by instructions the rules carry out (`vellum_rules`' `Instead::Instructions`),
        /// which may ask a player a question in the middle of a step. Each such card also has
        /// [`ReplacementKind::Draw`]. A replacement of a whole instruction to draw that has another
        /// player draw (`Rewrite::SplitOpponentDraw`) has this kind and
        /// [`ReplacementKind::DrawCount`], since its order among others is a choice.
        DrawInstructions,
        /// An object being put into a zone (`vellum_card`'s `Replaced::PutInto` and
        /// `Replaced::PutIntoNotCycled`), or entering the battlefield (`Replaced::Enters`).
        Move,
        /// Damage (`vellum_card`'s `Replaced::Damage`, `Replaced::DamageTo` and
        /// `Replaced::DamageToThis`).
        Damage,
        /// A player beginning a turn (`vellum_card`'s `Replaced::BeginTurn` and
        /// `Replaced::BeginExtraTurn`).
        BeginTurn,
        /// Token creation (`vellum_card`'s `Replaced::Tokens`).
        Tokens,
        /// Counters being put on a permanent and effects of other permanents that change
        /// how one enters (tapped or with counters).
        Counters,
        /// The number of cards a player would draw in one instruction (`Replaced::DrawOfAny`).
        DrawCount,
        /// A move replacement whose result can differ from another move replacement's of the same
        /// move, so the affected player may have to choose which applies: one that sends an object
        /// into exile with a counter, which can compete with one that exiles it without that
        /// counter, and a card's replacement of its own move into a graveyard by a shuffle into its
        /// owner's library (`vellum_card`'s `Replaced::ThisPutInto`), which can compete with one
        /// that exiles it instead. Each such card also has [`ReplacementKind::Move`]. A permanent's
        /// optional replacement of where a discarded card goes has this kind and
        /// [`ReplacementKind::Discard`], and one of its own death (`vellum_card`'s
        /// `Rewrite::MayToLibraryTop`) has it too.
        MoveChoice,
        /// A move replacement that can apply to a permanent entering the battlefield
        /// (`vellum_card`'s `Replaced::Enters`, or `Replaced::PutInto` the battlefield), so
        /// that one of a graveyard only, as "exile it instead", leaves entering alone. Each
        /// such card also has [`ReplacementKind::Move`]. A replacement of how a permanent enters that
        /// counts the permanents already there ("for each Angel you already control") or has it enter
        /// as a copy of one there (`vellum_card`'s `Rewrite::EnterAsCopyOf`) has this
        /// kind without that one, so that like abilities creating tokens resolve one after another.
        Entry,
        /// Milling (`vellum_card`'s `Replaced::Mill`).
        Mill,
        /// Gaining life (`vellum_card`'s `Replaced::GainLife`).
        LifeGain,
        /// Flipping coins (`vellum_card`'s `Replaced::CoinFlips`).
        CoinFlips,
        /// Lands or other permanents entering untapped whatever would have them enter tapped
        /// (`vellum_card`'s `Rewrite::EntersUntapped`), so that no player is asked to pay life
        /// for that. Each such card also has [`ReplacementKind::Counters`].
        EntersUntapped,
        /// A card being discarded because of an opponent's spell or ability (`vellum_card`'s
        /// `Replaced::DiscardedByOpponent`, an ability that works in its owner's hand, and
        /// `Replaced::ControllerDiscardsByOpponent`, one of a permanent of the player who
        /// discards). A card with the second also has [`ReplacementKind::MoveChoice`].
        Discard,
        /// A move replacement that exiles a card instead and links it to its permanent, one of
        /// whose abilities refers to the cards "exiled with" it (`vellum_card`'s
        /// `Rewrite::ToZone` of exile on a face that
        /// [reads them](vellum_card::Face::reads_exiled_with)). Each such card also has
        /// [`ReplacementKind::Move`] and [`ReplacementKind::MoveChoice`].
        ExileLink,
        /// Losing life, to an effect, to damage or by paying it (`vellum_card`'s
        /// `Replaced::LoseLife`).
        LifeLoss,
        /// Gaining more life by an amount added (`vellum_card`'s `Replaced::GainLife` with
        /// `Rewrite::Plus`), which can compete with an effect that multiplies the gain, so the
        /// player gaining the life may have to choose which applies first. Each such card also has
        /// [`ReplacementKind::LifeGain`].
        LifeGainPlus,
        /// A permanent exploring (`vellum_card`'s `Replaced::Explore`).
        Explore,
        /// A player proliferating (`vellum_card`'s `Replaced::Proliferate`).
        Proliferate,
        /// The untap of the permanent with the ability in its controller's untap step (`vellum_card`'s
        /// `Replaced::ThisUntapsInUntapStep`). A card that gives a permanent the ability has it too,
        /// so it says only whether the game may have one.
        Untap,
        /// Rolling one or more dice (`vellum_card`'s `Replaced::RollDie`).
        RollDie,
        /// A choice of which permanent transforms to replace a lethal loss of life.
        LethalLifeLoss,
        /// A player would lose the game.
        LosingGame,
        /// Damage reducing a life total below a number (`vellum_card`'s `Rewrite::DamageLifeFloor`).
        DamageLifeFloor,
        /// A player searching a library (`vellum_card`'s `Replaced::SearchLibrary`).
        SearchLibrary,
        /// A player surveiling (`vellum_card`'s `Replaced::Surveil`).
        Surveil,
        /// A permanent gives another a creature type as it enters, before other filters
        /// read its types. These abilities also replace [`ReplacementKind::Counters`].
        EntersWithType,
        /// A spell being countered by a spell or ability of the permanent's controller
        /// (`vellum_card`'s `Replaced::CounteredByYou`).
        Countering,
        /// A player choosing which of the coins they flipped to ignore (`vellum_card`'s
        /// `Rewrite::FlipTwoIgnoreOne`). Each such card also has [`ReplacementKind::CoinFlips`].
        CoinChoice,
        /// A permanent conniving (`vellum_card`'s `Replaced::Connive`).
        Connive,
        /// Milling some number of times as many cards (`vellum_card`'s `Rewrite::Multiply` of
        /// `Replaced::Mill`), so that the player milling may have to choose whether that or an
        /// addition applies first. Each such card also has [`ReplacementKind::Mill`].
        MillTimes,
        /// A player facing a villainous choice (`vellum_card`'s `Replaced::VillainousChoice`).
        VillainousChoice,
        /// Losing life from radiation (`vellum_card`'s `Replaced::RadiationLoss`), where the player
        /// may have to choose whether gaining the life instead or an effect that multiplies the
        /// loss applies first. Each such card also has [`ReplacementKind::LifeLoss`].
        RadiationLoss,
        /// A player scrying (`vellum_card`'s `Replaced::Scry`).
        Scry,
        /// A drawn card coming from the bottom of the library (`vellum_card`'s
        /// `Rewrite::DrawFromBottom`). It asks nothing and competes with no replacement of the
        /// draw, so a card with it has no [`ReplacementKind::Draw`].
        DrawFromBottom,
        /// A permanent changing the types or the size of another as it enters (`vellum_card`'s
        /// `Rewrite::EnterModified`), before other filters read what enters.
        EntersModified,
        /// A player copying a spell (`vellum_card`'s `Replaced::CopySpell`), whose extra copy may be
        /// given new targets.
        CopySpell,
        /// A player beginning a step of their turn (`vellum_card`'s `Replaced::BeginStep`), which
        /// they may skip instead.
        BeginStep,
        /// A choice made as dice are rolled: which roll to ignore, or whether to change a result
        /// (`vellum_card`'s `Rewrite::ExtraDieChooseIgnored`, `Rewrite::AdjustDie` and
        /// `Rewrite::ExchangeDieWithBasePt`). Each such card also has [`ReplacementKind::RollDie`].
        DieChoice,
    }
    /// The kind's bit in a [`Replaces`] mask.
    const fn bit(self) -> u64;
}

/// What a card's static abilities do that the layers' pass over the battlefield collects:
/// the [`ReplacementKind`]s they replace, one fact that is no replacement,
/// [`Replaces::PLAYER_RULE_CHANGE`], and, at the state's level only, whether a permanent may
/// have protection ([`Replaces::PROTECTION`]). It has the same three levels as [`Listens`]: every card
/// of the game ([`crate::GameTable::replaces_any`]), the permanents on the battlefield now
/// ([`crate::State::replacing`]) and the face of one card
/// ([`crate::Copiable::may_replace`]). Kept apart from [`Listens`] so that the gate of a
/// replacement is its own AND, and the 64 trigger kinds keep every bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Replaces(u64);

impl Replaces {
    pub const NONE: Replaces = Replaces(0);
    /// Not a replacement: a static ability of it changes a rule for players
    /// ([`crate::rule_changes::RuleKind::of_players`]). The layers' pass collects it with the
    /// replacement kinds, so it learns in the same read of each permanent whether any
    /// permanent changes a rule ([`crate::derive::Rederive::finish`]).
    pub const PLAYER_RULE_CHANGE: Replaces = Replaces(1 << 63);
    /// Not a replacement but a prevention effect: a continuous effect gave a permanent
    /// protection (see [CR 702.16e]): "Any damage that would be dealt by sources that have the
    /// stated quality to a permanent or player with protection is prevented." Only the state's
    /// level has it, set by the layers' pass when an effect that gives protection applied, so
    /// that damage, targets, blocks and attachments ask a permanent's protection only then.
    /// An effect that removed the protection again leaves it set, which costs those reads.
    ///
    /// [CR 702.16e]: https://yawgatog.com/resources/magic-rules/#R70216e
    pub const PROTECTION: Replaces = Replaces(1 << 62);
    /// Not a replacement: a permanent on the battlefield has a mana-changing ability
    /// ([`vellum_card::AbilityKind::ManaChange`]) that it has not lost. Collected in the layers'
    /// pass alongside replacements so checking for permanent mana changes stays one test.
    pub const MANA_CHANGE: Replaces = Replaces(1 << 61);

    /// The mask of one kind of replacement.
    #[inline]
    pub const fn kind(kind: ReplacementKind) -> Replaces {
        Replaces(kind.bit())
    }

    /// What both this and `other` have.
    #[inline]
    #[must_use]
    pub const fn common(self, other: Replaces) -> Replaces {
        Replaces(self.0 & other.0)
    }

    /// These but those of `other`.
    #[inline]
    #[must_use]
    pub const fn without(self, other: Replaces) -> Replaces {
        Replaces(self.0 & !other.0)
    }

    /// Whether it replaces events of `kind`.
    #[inline]
    pub const fn replaces(self, kind: ReplacementKind) -> bool {
        self.0 & Replaces::kind(kind).0 != 0
    }

    /// Whether it replaces any of the named kinds of events.
    #[inline]
    pub const fn replaces_any<const N: usize>(self, kinds: [ReplacementKind; N]) -> bool {
        let mut mask = 0;
        let mut index = 0;
        while index < N {
            mask |= kinds[index].bit();
            index += 1;
        }
        self.0 & mask != 0
    }

    /// Whether a static ability of it changes a rule for players.
    #[inline]
    pub const fn changes_player_rules(self) -> bool {
        self.0 & Replaces::PLAYER_RULE_CHANGE.0 != 0
    }

    /// Whether a permanent may have protection ([`Replaces::PROTECTION`]).
    #[inline]
    pub const fn protects(self) -> bool {
        self.0 & Replaces::PROTECTION.0 != 0
    }

    /// Whether a permanent may have a mana-changing ability ([`Replaces::MANA_CHANGE`]).
    #[inline]
    pub const fn has_mana_change(self) -> bool {
        self.0 & Replaces::MANA_CHANGE.0 != 0
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl std::ops::BitOr for Replaces {
    type Output = Replaces;

    #[inline]
    fn bitor(self, other: Replaces) -> Replaces {
        Replaces(self.0 | other.0)
    }
}

impl std::ops::BitOr<ReplacementKind> for Replaces {
    type Output = Replaces;

    #[inline]
    fn bitor(self, kind: ReplacementKind) -> Replaces {
        self | Replaces::kind(kind)
    }
}

impl std::ops::BitOrAssign for Replaces {
    #[inline]
    fn bitor_assign(&mut self, other: Replaces) {
        self.0 |= other.0;
    }
}

impl<L: Layout> Event<L> {
    /// The kind of event a trigger may listen to this as, or `None` if no trigger listens to
    /// it. A card discarded into a graveyard is a discard here and is put into the graveyard
    /// too ([`EventKind::PutIntoGraveyard`]), which `vellum_rules`' trigger matcher adds. A
    /// card leaving a graveyard is matched before it moves, not as this event.
    pub fn kind(&self) -> Option<EventKind> {
        self.matched().map(|matched| matched.kind())
    }
}

/// How a resolving effect changed a permanent's effective power and toughness.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Impact {
    Helpful,
    Harmful,
}
