//! Prompts: how a player answers a question and what the question is for.
//!
//! The engine asks one factored pick at a time (`docs/engine-architecture.md` §3, §7.1): an
//! object among objects, an option among options. A player answers a *prompt*: a whole scry, a
//! whole declaration of attackers, a search they may decline. A prompt is a run of picks, and
//! every pick of the run carries the same description of it, a [`Prompt`]:
//!
//! - its [`Purpose`], what the question is for, from a closed list. A purpose tunes wording,
//!   sound and motion, and nothing else;
//! - its [`Shape`], how the player answers, which the purpose fixes ([`Purpose::shape`]): two
//!   questions answered differently are two shapes, or one shape with different parameters;
//! - the shape's parameters ([`Prompt::count`], [`Prompt::most`], [`Prompt::places`],
//!   [`Prompt::cost`]), and, beside the record in the decision, the set of objects the prompt
//!   is *about* beyond the pick's own candidates;
//! - the [`Part`] of the shape this pick answers.
//!
//! A consumer folds a run into one prompt from these alone and never from the card asking: a
//! card whose question fits a shape and a purpose here needs no code anywhere else. A new
//! purpose is one entry of the list below and its wording.
//!
//! # The object set
//!
//! This crate knows no slots, so the set lives beside the record, in the decision. What it
//! holds is fixed by the shape and the part, never by the purpose:
//!
//! - at a [`Part::Whether`] or [`Part::Instead`], the objects the picks after a yes choose
//!   among; the pick after a [`Part::Whether`] carries the same set, of which its candidates
//!   are one of each group of interchangeable objects;
//! - at a [`Part::Aim`], the objects being aimed;
//! - for a [`Shape::YesNo`] or a [`Shape::Mode`], the objects the question is about;
//! - for a [`Shape::Divide`], the objects still to be given a share, the first of them next;
//! - for permanents separated into piles ([`Purpose::SeparateRevealed`]), those already put into
//!   a pile, which are not to separate any more;
//! - otherwise nothing.
//!
//! The cards a prompt shows are those of the zone its objects lie in (the set's, or else the
//! candidates'): the top [`Prompt::count`] cards of that library when a count is given, the
//! whole hand or graveyard otherwise, and a permanent where it lies.
//!
//! # Runs
//!
//! Each shape says which picks its run is made of and in what order they come; the rules that
//! ask them are cited at each purpose. A pick the engine does not ask, because one answer was
//! left, is skipped in the run and its answer taken as given (§7.2).

use crate::counter::CounterKind;
use crate::mana::ManaCost;

/// How a player answers a prompt. The list is closed: the UI builds each shape once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Shape {
    /// Pick objects, then confirm: as few as none, when a pick offers its end or the run
    /// opens with a [`Part::Whether`], and as many as [`Prompt::most`]. The run is, in order:
    /// a [`Part::Whether`] or [`Part::Instead`] (a yes or no), where the prompt may be
    /// declined or has an alternative; a [`Part::Count`] (a number), where the count is
    /// announced before the objects; then one [`Part::Pick`] for each object, and for the
    /// end. Objects are answered in the order the engine offers them.
    Pick,
    /// Put things in an order: one [`Part::Pick`] for each, the first taken first.
    Order,
    /// Deal cards out between two destinations ([`Prompt::places`]), in order where the
    /// destination keeps one. The run asks for the first destination's cards
    /// ([`Part::First`]), which takes at most [`Prompt::most`] of them, exactly that many
    /// when its picks offer no end; then for the order of the second's ([`Part::Second`]),
    /// which takes the rest. A run that opens at [`Part::Second`] has its first destination
    /// settled.
    Split,
    /// Yes or no, in one [`Part::Pick`].
    YesNo,
    /// A number, in one [`Part::Pick`].
    Number,
    /// One of a few options, in one [`Part::Pick`] per choice.
    Mode,
    /// One entry of a catalog: a color, a creature type, a card name. One [`Part::Pick`],
    /// whose candidates name the catalog's entries in the catalog's own order.
    Catalog,
    /// Divide an amount among recipients
    /// ([CR 601.2d](https://yawgatog.com/resources/magic-rules/#R6012d)): "If the spell
    /// requires the player to divide or distribute an effect (such as damage or counters)
    /// among one or more targets, the player announces the division. Each of these targets
    /// must receive at least one of whatever is being divided." One [`Part::Pick`], a number,
    /// for each recipient in turn; [`Prompt::count`] is the whole amount and [`Prompt::most`]
    /// what is left of it.
    Divide,
    /// Pay a cost with permanents: tap them one [`Part::Pick`] at a time until the cost is
    /// met or the player ends, or take a whole payment the engine worked out
    /// ([`Part::Plan`]). [`Prompt::cost`] is the mana still to pay, [`Prompt::count`] an
    /// amount that is not mana (the power a crew cost asks) and [`Prompt::most`] what is left
    /// of it.
    Pay,
    /// Choose objects and what each is aimed at: one [`Part::Pick`] for an object, or for the
    /// end, each followed by a [`Part::Aim`] where the object has more than one thing to be
    /// aimed at.
    Declare,
    /// One [`Part::Pick`] for a card on the mat, then one [`Part::Aim`] for an
    /// entry in [`crate::throw::AIMS`].
    Throw,
}

impl Shape {
    /// Every shape.
    pub const ALL: &[Shape] = &[
        Shape::Pick,
        Shape::Order,
        Shape::Split,
        Shape::YesNo,
        Shape::Number,
        Shape::Mode,
        Shape::Catalog,
        Shape::Divide,
        Shape::Pay,
        Shape::Declare,
        Shape::Throw,
    ];
}

/// The purposes: each with its name, as wording and data key it, and the shape it is answered
/// in. A `const fn` cannot enumerate an enum's variants.
macro_rules! purposes {
    ($($(#[$doc:meta])* $variant:ident = $name:literal => $shape:ident),* $(,)?) => {
        /// What a prompt is for. The list is closed. A purpose says nothing of how the prompt
        /// is answered, only what its words, sounds and motion are, so adding one is an entry
        /// here and its wording.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum Purpose {
            $($(#[$doc])* $variant),*
        }

        impl Purpose {
            /// Every purpose.
            pub const ALL: &[Purpose] = &[$(Purpose::$variant),*];

            /// Its name, in wording tables, text snapshots and on the wire.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Purpose::$variant => $name),*
                }
            }

            /// How a prompt for this purpose is answered.
            pub const fn shape(self) -> Shape {
                match self {
                    $(Purpose::$variant => Shape::$shape),*
                }
            }
        }
    };
}

mod purposes;
pub use purposes::Purpose;

impl Purpose {
    pub const fn is_search(self) -> bool {
        matches!(
            self,
            Self::Search
                | Self::SearchPair
                | Self::SearchDifferentNames
                | Self::SearchDifferentPowers
        )
    }

    /// [`Purpose::Learn`]'s option to reveal a Lesson card from outside the game.
    pub const LEARN_LESSON: u8 = 0;
    /// [`Purpose::Learn`]'s option to discard a card, then draw a card.
    pub const LEARN_REDRAW: u8 = 1;
    /// [`Purpose::Learn`]'s option to do nothing.
    pub const LEARN_NOTHING: u8 = 2;
    /// [`Purpose::ChooseSticker`]'s option to put no sticker on the object. Any other option is a
    /// sticker's number, [`Purpose::sticker_option`].
    pub const NO_STICKER: u8 = 0;

    /// The number of the option that offers `sticker`, counted from 1 through the player's sheets
    /// in order.
    pub const fn sticker_option(sticker: crate::StickerId) -> u8 {
        sticker.sheet * crate::SheetId::SLOTS + sticker.slot + 1
    }

    /// The sticker that option `number` offers: none for [`Purpose::NO_STICKER`].
    pub const fn sticker_of_option(number: u8) -> Option<crate::StickerId> {
        if number == Purpose::NO_STICKER {
            return None;
        }
        Some(crate::StickerId {
            sheet: (number - 1) / crate::SheetId::SLOTS,
            slot: (number - 1) % crate::SheetId::SLOTS,
        })
    }

    /// The letter that option `place` of [`Purpose::ChooseLetter`] offers, counted from 0 for A.
    ///
    /// # Panics
    ///
    /// From 26.
    pub fn letter(place: u8) -> &'static str {
        let place = usize::from(place);
        &"ABCDEFGHIJKLMNOPQRSTUVWXYZ"[place..=place]
    }

    /// The options of [`Purpose::SearchZone`].
    pub const SEARCH_LIBRARY: u8 = 0;
    pub const SEARCH_GRAVEYARD: u8 = 1;
    pub const SEARCH_BOTH: u8 = 2;
    pub const SEARCH_HAND_GRAVEYARD: u8 = 3;
    pub const SEARCH_ALL: u8 = 4;
    pub const SEARCH_HAND: u8 = 5;
    pub const SEARCH_HAND_LIBRARY: u8 = 6;

    /// Whether it asks for cards of a reveal, up to one of each card type
    /// ([`Purpose::TakeByType`], [`Purpose::TakeByCastType`]).
    pub const fn takes_by_type(self) -> bool {
        matches!(self, Self::TakeByType | Self::TakeByCastType)
    }

    /// Whether its cards are separated into two piles ([`Purpose::Separate`],
    /// [`Purpose::SeparateRevealed`], [`Purpose::BlockerPile`]).
    pub const fn separates(self) -> bool {
        matches!(
            self,
            Self::Separate | Self::SeparateRevealed | Self::BlockerPile
        )
    }

    /// Whether it is a yes or no whose two answers a player reads as the options of a modal
    /// ability, each naming what it does.
    pub const fn answers_are_modes(self) -> bool {
        matches!(
            self,
            Self::Fabricate | Self::Endure | Self::PutOrRemoveCounter | Self::Riot
        )
    }

    /// Whether it asks for one of two piles ([`Purpose::ChoosePile`],
    /// [`Purpose::ChooseRevealedPile`]).
    pub const fn chooses_pile(self) -> bool {
        matches!(
            self,
            Self::ChoosePile | Self::ChooseRevealedPile | Self::ExiledPiles
        )
    }
}

/// Which part of its prompt's shape one pick answers. Before this said so, the kind of the
/// decision did: in a scry a pick that offered an end chose for the bottom, and one that did
/// not chose for the top.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Part {
    /// The shape's ordinary pick: an object, an option, a number, or the end of the picks.
    #[default]
    Pick,
    /// Yes or no, before the picks: whether to make them at all. The object set holds what a
    /// yes then picks among; a no ends the prompt.
    Whether,
    /// Yes or no, before the picks: whether to answer with one of the object set in place of
    /// the [`Prompt::most`] picks a no asks for among all the cards of their zone, as "discard
    /// two cards unless you discard a basic land card"
    /// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "This means the
    /// same thing as '[A player may do something else]. If [that player doesn't], [do
    /// something].'"
    Instead,
    /// A number, before the picks: how many of them follow, at most [`Prompt::most`]
    /// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)): "If the spell has a
    /// variable number of targets, the player announces how many targets they will choose
    /// before they announce those targets".
    Count,
    /// A card for the first of a split's destinations, or the end of them.
    First,
    /// A card for the second of a split's destinations.
    Second,
    /// What the object just picked, or each object of the set, is aimed at: the player or
    /// planeswalker an attacker attacks, the attacker a blocker blocks.
    Aim,
    /// A whole payment at once, one of those the engine worked out.
    Plan,
    /// A mode with an additional cost, which the caster can confirm even when only one is legal.
    CostedMode,
}

/// Where a prompt puts a card: a zone, and for a library which end and in what order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Place {
    /// Nowhere: the card stays where it is, or the prompt has no such destination.
    #[default]
    None,
    /// The top of its owner's library, each card under the one picked before: the first
    /// picked ends on top.
    Top,
    /// The top of its owner's library, each card on the one picked before: the last picked
    /// ends on top.
    OnTop,
    /// The bottom of its owner's library, each card under the one picked before.
    Bottom,
    Hand,
    Graveyard,
    Exile,
    Battlefield,
    /// The pile labelled "left" of two that creatures are divided into, which stay on the
    /// battlefield (see CR 700.3b).
    LeftPile,
    /// The pile labelled "right".
    RightPile,
}

impl Place {
    /// Whether the order of the cards put here matters: the ends of a library keep one
    /// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two
    /// or more cards in a specific position in a library at the same time, the owner of those
    /// cards may arrange them in any order."
    pub const fn ordered(self) -> bool {
        matches!(self, Place::Top | Place::OnTop | Place::Bottom)
    }
}

/// What the next instruction does with a chosen pile of permanents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PileConsequence {
    Sacrifice = 1,
    Destroy,
    Attack,
    Block,
}

/// What a decision says of the prompt its pick belongs to, in place of a kind of question per
/// card. Every pick of a run carries the prompt's purpose and its parameters as they stand at
/// that pick: a count still to choose falls as the run goes.
///
/// It is plain data with no slot in it, the same in every layout of the state, and small: a
/// decision holds it beside its player and kind, and its object set, in the bytes the old
/// per-card question took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub purpose: Purpose,
    pub part: Part,
    /// How much the prompt is about as a whole: the number of cards on top of a library being
    /// looked at, the power a crew cost asks, the life a payment costs, the amount to divide.
    /// Zero says nothing: every card of the zone is shown.
    pub count: u16,
    /// For [`Purpose::PayCounters`], [`Purpose::RemoveCounters`] and
    /// [`Purpose::PayAnyCounters`], the kind of counter as an
    /// index into [`CounterKind::ALL`].
    /// Otherwise, how much this part still takes at most: the objects still to pick, the cards still to
    /// go to a split's first destination, the power still to tap, the amount still to divide.
    /// Zero where the shape counts nothing (yes or no, a mode, a number) or sets no limit.
    pub most: u16,
    /// Where the cards go. For a split, its two destinations, in the order the run asks for
    /// them. For a pick, where a picked card goes, first. For a yes or no about a card, where
    /// it goes on a yes, then on a no.
    pub places: [Place; 2],
    /// The mana the prompt is about: what an "unless" asks, what is still to pay.
    pub cost: ManaCost,
}

// Keep Small-range counts hashing as single bytes so pinned Small corpus hashes are unchanged.
impl core::hash::Hash for Prompt {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.purpose.hash(state);
        self.part.hash(state);
        if let Ok(count) = u8::try_from(self.count) {
            count.hash(state);
        } else {
            self.count.hash(state);
        }
        if let Ok(most) = u8::try_from(self.most) {
            most.hash(state);
        } else {
            self.most.hash(state);
        }
        self.places.hash(state);
        self.cost.hash(state);
    }
}

// A decision is copied with the state, and this must fit beside its player, decider and kind
// without growing it: with a 12-byte `ManaCost` and two `u16` counters it is 20 bytes, and
// `Decision<Small>` keeps the 312-byte size its own assertion checks.
const _: () = assert!(size_of::<Prompt>() <= 20 && align_of::<Prompt>() <= 2);

impl Prompt {
    /// A prompt for `purpose` whose pick is the shape's ordinary one, with no parameters.
    pub const fn new(purpose: Purpose) -> Prompt {
        Prompt {
            purpose,
            part: Part::Pick,
            count: 0,
            most: 0,
            places: [Place::None; 2],
            cost: ManaCost::NONE,
        }
    }

    /// How the prompt is answered.
    pub const fn shape(self) -> Shape {
        self.purpose.shape()
    }

    /// Whether this pick only orders cards bound for the bottom of a library: the second part
    /// of a split, which takes every card left, sending them to the bottom. Which cards go
    /// there is settled; only their order is left, which matters only once a player reaches
    /// the bottom of that library.
    pub const fn orders_library_bottom(self) -> bool {
        matches!(self.shape(), Shape::Split)
            && matches!(self.part, Part::Second)
            && matches!(self.places[1], Place::Bottom)
    }

    /// This prompt, for the pick that answers `part` of it.
    #[must_use]
    pub const fn part(mut self, part: Part) -> Prompt {
        self.part = part;
        self
    }

    /// This prompt for one choice that is the vote of the player in `seat`, asked of another player who
    /// chooses how each player votes ([`crate::Governed::ChooseVotes`]). The count is one more than
    /// the seat, since no object of that player's is part of the question.
    #[must_use]
    pub const fn vote_of(self, seat: u8) -> Prompt {
        self.count(seat as u16 + 1).most(1)
    }

    /// The seat of the player whose vote this asks another player for ([`Prompt::vote_of`]), if it
    /// asks that. Any other choice of one value, object or player has no count, or says where the
    /// object goes, as [`Prompt::exile_one_of_own`] does.
    pub const fn votes_for(&self) -> Option<u8> {
        if matches!(
            self.purpose,
            Purpose::Vote | Purpose::Choose | Purpose::ChoosePlayer
        ) && matches!(self.part, Part::Pick)
            && matches!(self.places, [Place::None, Place::None])
            && self.most == 1
            && self.count > 0
        {
            #[allow(clippy::cast_possible_truncation, reason = "one more than a seat")]
            Some(self.count as u8 - 1)
        } else {
            None
        }
    }

    /// This prompt for one player's part of a payment that several players make together, who have
    /// paid `total` so far ([`crate::ChoiceEffect::JoinMana`]). `most` is one more than the total,
    /// since a prompt whose payment is nobody else's leaves it at zero.
    #[must_use]
    pub const fn joining(self, total: u16) -> Prompt {
        self.most(total.saturating_add(1))
    }

    /// What all players have paid so far where this asks for one player's part of a payment they
    /// make together ([`Prompt::joining`]).
    pub const fn joined_total(&self) -> Option<u16> {
        if matches!(self.purpose, Purpose::PayUpTo) {
            self.most.checked_sub(1)
        } else {
            None
        }
    }

    /// This prompt about `count` as a whole ([`Prompt::count`]).
    #[must_use]
    pub const fn count(mut self, count: u16) -> Prompt {
        self.count = count;
        self
    }

    /// This prompt taking as many as the player likes, none included: "put any number of
    /// permanent cards from your hand onto the battlefield".
    #[must_use]
    pub const fn any_number(self) -> Prompt {
        self.most(u16::MAX)
    }

    /// This prompt taking at most `most` more ([`Prompt::most`]).
    #[must_use]
    pub const fn most(mut self, most: u16) -> Prompt {
        self.most = most;
        self
    }

    /// This prompt putting cards in `first`, then `second` ([`Prompt::places`]).
    #[must_use]
    pub const fn places(mut self, first: Place, second: Place) -> Prompt {
        self.places = [first, second];
        self
    }

    /// An optional payment of a player's counters, in the existing prompt record.
    pub const fn pay_counters(kind: CounterKind, count: u8) -> Prompt {
        Self::new(Purpose::PayCounters)
            .count(count as u16)
            .most(kind as u16)
    }

    /// An optional removal of `count` counters of `kind` from the source, as its cost.
    pub const fn remove_counters(kind: CounterKind, count: u8) -> Prompt {
        Self::new(Purpose::RemoveCounters)
            .count(count as u16)
            .most(kind as u16)
    }

    /// A choice of how many of a player's counters of `kind` to pay, from 0 to `most`.
    pub const fn pay_any_counters(kind: CounterKind, most: u16) -> Prompt {
        Self::new(Purpose::PayAnyCounters)
            .count(most)
            .most(kind as u16)
    }

    /// A choice of how much life to pay, from 0 to `most`.
    pub const fn pay_any_life(most: u16) -> Prompt {
        Self::new(Purpose::PayAnyLife).count(most)
    }

    /// A pick of the permanents that each lose a counter of `kind`.
    pub const fn remove_counter_each(kind: CounterKind) -> Prompt {
        Self::new(Purpose::RemoveCounterEach).count(kind as u16)
    }

    /// A pick of the permanents that each lose all their counters, of every kind
    /// ([`Purpose::RemoveCounterEach`]): the count is no kind's place.
    pub const fn remove_all_counters_each() -> Prompt {
        Self::new(Purpose::RemoveCounterEach).count(u16::MAX)
    }

    /// A pick of any number of cards to discard as a permanent enters
    /// ([`crate::EntryAction::DiscardForCounters`]): the count is no number a discard has.
    pub const fn discard_any_number() -> Prompt {
        Self::new(Purpose::Discard).count(u16::MAX)
    }

    /// Whether this is [`Prompt::discard_any_number`].
    pub fn discards_any_number(self) -> bool {
        self.purpose == Purpose::Discard && self.count == u16::MAX
    }

    /// Whether this is [`Prompt::remove_all_counters_each`].
    pub fn removes_all_counters(self) -> bool {
        self.purpose == Purpose::RemoveCounterEach && self.count == u16::MAX
    }

    /// The choice of which kind of counter to remove next from `player`
    /// ([`Purpose::RemoveCounterKind`]): the count is one more than their seat, since a prompt
    /// about a player has no object to be about.
    pub const fn remove_counter_of(player: crate::ids::Seat) -> Prompt {
        Self::new(Purpose::RemoveCounterKind).count(player as u16 + 1)
    }

    /// The choice of which kind of counter to move next from a permanent onto another
    /// ([`Purpose::RemoveCounterKind`]), which has a most of 1 so that it is told from a removal.
    pub const fn move_counter_kind() -> Prompt {
        Self::new(Purpose::RemoveCounterKind).most(1)
    }

    /// Whether the counter a [`Purpose::RemoveCounterKind`] prompt takes goes onto another
    /// permanent ([`Prompt::move_counter_kind`]).
    pub fn moves_counter(self) -> bool {
        self.purpose == Purpose::RemoveCounterKind && self.most == 1
    }

    /// The object a player exiles of their own permanents, hand and graveyard
    /// ([`crate::ChoiceEffect::ExileOneOfOwn`]). The count is the one object exiled, which tells it
    /// from a choice of a card that an effect exiles for its controller's good.
    pub const fn exile_one_of_own() -> Prompt {
        Self::new(Purpose::Choose)
            .count(1)
            .most(1)
            .places(Place::Exile, Place::None)
    }

    /// Whether this is [`Prompt::exile_one_of_own`].
    pub fn exiles_one_of_own(self) -> bool {
        self == Self::exile_one_of_own()
    }

    /// A choice of a damage source. The count holds the color words after text changes,
    /// or the type mask with the high bit set. Zero asks for any source.
    pub fn damage_source(filter: crate::Filter, words: &crate::Words) -> Prompt {
        let restriction = if let crate::Filter::ColorWords(colors) = filter {
            u16::from(colors.read(words).0)
        } else if let crate::Filter::Types(types) = filter {
            types.0 | Self::SOURCE_TYPES
        } else {
            0
        };
        Self::new(Purpose::DamageSource).count(restriction)
    }

    const SOURCE_TYPES: u16 = 1 << 15;

    /// The color or type that qualifies the source in the question.
    pub fn source_restriction(self) -> Option<crate::Filter> {
        if self.purpose != Purpose::DamageSource || self.count == 0 {
            None
        } else if self.count & Self::SOURCE_TYPES != 0 {
            Some(crate::Filter::Types(crate::Types(
                self.count & !Self::SOURCE_TYPES,
            )))
        } else {
            Some(crate::Filter::Colors(crate::Colors(
                u8::try_from(self.count).ok()?,
            )))
        }
    }

    /// Whether to prevent `count` of the damage a source would deal to `player`
    /// ([`Purpose::MayPrevent`]): the most is one more than their seat.
    pub const fn may_prevent(player: crate::ids::Seat, count: u16) -> Prompt {
        Self::new(Purpose::MayPrevent)
            .count(count)
            .most(player as u16 + 1)
    }

    /// The player a [`Purpose::MayPrevent`] prompt prevents damage to, or `None` for any other
    /// ([`Prompt::may_prevent`]).
    pub fn prevents_damage_to(self) -> Option<crate::ids::Seat> {
        if self.purpose != Purpose::MayPrevent {
            return None;
        }
        let seat = self.most.checked_sub(1)?;
        u8::try_from(seat).ok().and_then(crate::ids::Seat::try_new)
    }

    /// The roll to ignore of the dice `roller` rolled ([`Purpose::IgnoreDie`]): the most is one more
    /// than their seat.
    pub const fn ignore_die(roller: crate::ids::Seat) -> Prompt {
        Self::new(Purpose::IgnoreDie).most(roller as u16 + 1)
    }

    /// The player whose dice a [`Purpose::IgnoreDie`] prompt offers, or `None` for any other
    /// ([`Prompt::ignore_die`]).
    pub fn die_roller(self) -> Option<crate::ids::Seat> {
        if self.purpose != Purpose::IgnoreDie {
            return None;
        }
        let seat = self.most.checked_sub(1)?;
        u8::try_from(seat).ok().and_then(crate::ids::Seat::try_new)
    }

    /// The die whose result to change for `payment` ([`Purpose::AdjustDie`]), of results raised by
    /// `raise`. The count is the life to pay, or above any amount of life the place of the counter's
    /// kind in [`CounterKind::ALL`].
    pub const fn adjust_die(payment: crate::DieAdjustmentPayment, raise: u16) -> Prompt {
        let count = match payment {
            crate::DieAdjustmentPayment::Life(n) => n as u16,
            crate::DieAdjustmentPayment::RemoveCounter(kind) => Self::A_COUNTER + kind as u16,
        };
        Self::new(Purpose::AdjustDie).count(count).most(raise)
    }

    const A_COUNTER: u16 = 1 << 8;

    /// What a [`Purpose::AdjustDie`] prompt offers to pay, or `None` for any other
    /// ([`Prompt::adjust_die`]).
    pub fn adjusts_die_for(self) -> Option<crate::DieAdjustmentPayment> {
        if self.purpose != Purpose::AdjustDie {
            return None;
        }
        match self.count.checked_sub(Self::A_COUNTER) {
            Some(place) => (CounterKind::ALL.get(usize::from(place)))
                .map(|&kind| crate::DieAdjustmentPayment::RemoveCounter(kind)),
            None => Some(crate::DieAdjustmentPayment::Life(
                u8::try_from(self.count).ok()?,
            )),
        }
    }

    /// Whether a die's result is exchanged with a base power of `power` or a base toughness of
    /// `toughness` ([`Purpose::ExchangeBaseStat`]): the count and the most, each offset so that a
    /// number below 0 fits, and held at the ends of that range.
    pub fn exchange_base_stat(power: i64, toughness: i64) -> Prompt {
        let offset = |stat: i64| {
            let stat = stat.clamp(-Self::STAT_OFFSET, Self::STAT_OFFSET - 1);
            u16::try_from(stat + Self::STAT_OFFSET).unwrap_or(0)
        };
        Self::new(Purpose::ExchangeBaseStat)
            .count(offset(power))
            .most(offset(toughness))
    }

    const STAT_OFFSET: i64 = 1 << 15;

    /// The base power and base toughness that a [`Purpose::ExchangeBaseStat`] prompt offers, or
    /// `None` for any other ([`Prompt::exchange_base_stat`]).
    pub fn exchanged_base_stats(self) -> Option<[i64; 2]> {
        (self.purpose == Purpose::ExchangeBaseStat)
            .then(|| [self.count, self.most].map(|stat| i64::from(stat) - Self::STAT_OFFSET))
    }

    /// The choice of one of two piles of permanents `player` controls, `count` in all
    /// ([`Purpose::ChooseRevealedPile`]): the most is one more than their seat, which tells it from
    /// a choice of cards on top of a library.
    pub const fn pile_of_permanents(player: crate::ids::Seat, count: u16) -> Prompt {
        Self::new(Purpose::ChooseRevealedPile)
            .count(count)
            .most(player as u16 + 1)
    }

    /// The low byte of `most` holds the seat plus one. A seat fits in a byte, so
    /// the high byte can describe the choice without growing every decision.
    #[must_use]
    pub const fn with_pile_consequence(mut self, consequence: PileConsequence) -> Self {
        self.most = u16::from_le_bytes([self.most.to_le_bytes()[0], consequence as u8]);
        self
    }

    /// The instruction for this pile, absent for library cards and combat labels.
    pub fn pile_consequence(self) -> Option<PileConsequence> {
        use PileConsequence::{Attack, Block, Destroy, Sacrifice};
        self.separated_permanents_of()?;
        [Sacrifice, Destroy, Attack, Block]
            .into_iter()
            .find(|&effect| effect as u8 == self.most.to_le_bytes()[1])
    }

    /// The choice of a label for the attacker in the slot numbered `attacker`, between the "left"
    /// and the "right" pile of `player`'s creatures ([`crate::LeftRight::LabelAttackers`]): a
    /// [`Prompt::pile_of_permanents`] whose count is the attacker's slot.
    pub const fn label_for_attacker(player: crate::ids::Seat, attacker: u16) -> Prompt {
        Self::pile_of_permanents(player, attacker).places(Place::LeftPile, Place::RightPile)
    }

    /// The number of the slot of the attacker a [`Prompt::label_for_attacker`] is about, or `None`
    /// for any other prompt.
    pub fn labelled_attacker(self) -> Option<u16> {
        (self.purpose == Purpose::ChooseRevealedPile && self.labels_piles()).then_some(self.count)
    }

    /// Whether both of its piles lie face down and one of them is to be exiled, the other to be
    /// searched (Phyrexian Portal). The rules say so with a place of exile for both piles.
    pub fn exiles_a_pile(self) -> bool {
        self.places == [Place::Exile, Place::Exile]
    }

    /// Whether its two piles are labelled "left" and "right".
    pub fn labels_piles(self) -> bool {
        self.places == [Place::LeftPile, Place::RightPile]
    }

    /// The player whose permanents a [`Purpose::ChooseRevealedPile`] prompt separates, or `None`
    /// for one about cards ([`Prompt::pile_of_permanents`]).
    pub fn separated_permanents_of(self) -> Option<crate::ids::Seat> {
        if self.purpose != Purpose::ChooseRevealedPile {
            return None;
        }
        crate::ids::Seat::try_new(self.most.to_le_bytes()[0].checked_sub(1)?)
    }

    /// The player a [`Purpose::RemoveCounterKind`] prompt removes a counter from, or `None` for one
    /// about a permanent ([`Prompt::remove_counter_of`]).
    pub fn counters_of_player(self) -> Option<crate::ids::Seat> {
        if self.purpose != Purpose::RemoveCounterKind {
            return None;
        }
        let seat = self.count.checked_sub(1)?;
        u8::try_from(seat).ok().and_then(crate::ids::Seat::try_new)
    }

    /// A choice of how many counters of `kind` to put on a permanent, from 0 to `most`.
    pub const fn put_counters(kind: CounterKind, most: u8) -> Prompt {
        Self::new(Purpose::PutCounters)
            .count(most as u16)
            .most(kind as u16)
    }

    /// The permanent one counter of `kind` goes on ([`Purpose::PutCounterOn`]). The count is the
    /// kind's place in [`CounterKind::ALL`], since the most is the one pick.
    pub const fn put_counter_on(kind: CounterKind) -> Prompt {
        Self::new(Purpose::PutCounterOn).count(kind as u16).most(1)
    }

    /// How many counters of `kind`, `most` at the greatest, to remove as a spell is cast so that it
    /// costs less ([`Purpose::RemoveCountersForReduction`]).
    pub const fn remove_counters_for_reduction(kind: CounterKind, most: u16) -> Prompt {
        Self::new(Purpose::RemoveCountersForReduction)
            .count(most)
            .most(kind as u16)
    }

    /// The kind of counter paid, removed or put, for [`Purpose::PayCounters`],
    /// [`Purpose::RemoveCounters`], [`Purpose::RemoveCountersForReduction`], [`Purpose::PayAnyCounters`] and [`Purpose::PutCounters`].
    pub fn counter_kind(self) -> Option<CounterKind> {
        if matches!(
            self.purpose,
            Purpose::PayCounters
                | Purpose::RemoveCounters
                | Purpose::PayAnyCounters
                | Purpose::PutCounters
                | Purpose::RemoveCountersForReduction
        ) {
            CounterKind::ALL.get(usize::from(self.most)).copied()
        } else {
            None
        }
    }

    /// The kind and count of counters to pay or remove, for [`Purpose::PayCounters`] and
    /// [`Purpose::RemoveCounters`].
    pub fn counter_cost(self) -> Option<(CounterKind, u8)> {
        if matches!(self.purpose, Purpose::PayCounters | Purpose::RemoveCounters) {
            let count = u8::try_from(self.count).ok()?;
            CounterKind::ALL
                .get(usize::from(self.most))
                .map(|&kind| (kind, count))
        } else {
            None
        }
    }

    /// This prompt about the mana cost `cost` ([`Prompt::cost`]).
    #[must_use]
    pub const fn cost(mut self, cost: ManaCost) -> Prompt {
        self.cost = cost;
        self
    }
}

#[cfg(test)]
mod tests;
