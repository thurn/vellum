//! Whether a game fits a [`Layout`]: its decks the slots a player's deck is given, its tokens
//! the pool, each of its lists the room the layout gives that list. A game that does not is
//! refused where a state of the layout is made, with a [`Misfit`] and never a panic
//! ([`State::deal`], [`State::try_relayout`]).
//!
//! Implements: none. Checks whether game data fits a storage layout.

use std::fmt;

use vellum_card::mana::{HybridCounts as _, SymbolCount};

use crate::decision::{Candidates, OPTIONS, Opt};
use crate::format::Teams;
use crate::ids::{CardId, Seat, SlotId, SlotPlace};
use crate::last_known::{ChangedNames as _, DepartedSpell, LastKnown, OtherNames as _};
use crate::layout::{Item, Layout, Number, Queue, Table, UnsignedNumber as _};
use crate::memos::Memo;
use crate::object::{Derived, Object};
use crate::pending::{CastStep, Casting, Pending, Resolving, hidden_pick_of};
use crate::player::Player;
use crate::relayout::Relayout;
use crate::seating::Seating as _;
use crate::stack::{SpentMana, StackEntry};
use crate::stacks::{TokenMultiplicity, TriggerBatch};
use crate::state::State;
use crate::subgame::{CompletedTurns, OuterGame};
use crate::table::GameTable;

/// Why a game does not fit a layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Misfit {
    /// A deck has more cards than the layout has slots for one player's
    /// ([`SlotId::DECK_SLOTS`]).
    DeckTooLarge {
        player: Seat,
        cards: usize,
        slots: usize,
    },
    /// A token or spell copy sits past the layout's pool: the game has had more of them at
    /// once than the pool's `slots`.
    PoolTooSmall { slots: usize },
    /// One of the game's lists is longer than the layout lets it grow.
    ListTooLong {
        list: &'static str,
        len: usize,
        capacity: usize,
    },
    /// The game seats more players than the layout has room for ([`SlotId::PLAYERS`]): a
    /// game of more than two is dealt in [`crate::Large`].
    TooManySeats { seats: usize, room: usize },
    /// A game between teams requires Large, which records them ([`crate::State::team`]), however
    /// few players it seats.
    Teams,
    /// The game's table holds more distinct cards, tokens and emblems than the layout's game
    /// index numbers ([`CardId::COUNT`] of its [`Layout::Card`]).
    TooManyCards { cards: usize, indices: usize },
    /// The layout cannot represent a recorded answer or option, or has no matching slot
    /// for a hidden pick.
    IndexTooWide { index: usize },
    /// An active subgame or its completed turns require Large.
    Subgame,
    /// The game as it was before the spell being cast, which only Large keeps
    /// ([`crate::State::keep_before_cast`]).
    BeforeCast,
    /// A restarted game in which a card asks about starting decks requires Large, which records
    /// them ([`crate::State::record_starting_decks`]).
    StartingDecks,
    /// An ability on the stack remembers the mana spent on its X, which only Large holds
    /// ([`crate::state::SpentMana`]).
    SpentOnX,
    /// A token stack with multiplicity greater than 1 requires Large.
    TokenStack,
    /// A batched trigger or stack entry requires Large.
    BatchedTrigger,
    /// A game with commanders requires a layout that keeps a command zone
    /// ([`crate::command_zone`]).
    Commanders,
    /// A game with an Attraction deck requires a layout that keeps a command zone
    /// ([`crate::attractions`]).
    Supplements,
    /// A permanent that left had several names chosen for it, which its abilities may still read
    /// ([`crate::last_known::OtherNames`]).
    DepartedNames,
    /// A game for ante requires a layout that keeps an ante zone ([`crate::ante`]).
    Ante,
    /// The shared-deck format can't be played for ante in any layout, since a card in its
    /// library has no owner.
    AnteShared,
    /// A game not for ante has a card in a deck or a sideboard that only a game for ante may
    /// have ([`vellum_card::Ability::ONLY_FOR_ANTE`]). No layout deals it.
    NeedsAnte,
    /// A numeric quantity (power, toughness, counters, damage, mana, life or a tracker count)
    /// is outside what the layout's numeric type can represent.
    ValueOutOfRange {
        quantity: &'static str,
        value: i64,
        min: i64,
        max: i64,
    },
}

impl fmt::Display for Misfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Misfit::Subgame => f.write_str("subgames require the Large layout"),
            Misfit::BeforeCast => {
                f.write_str("a cast that may be undone requires the Large layout")
            }
            Misfit::StartingDecks => {
                f.write_str("a restarted game's starting decks require the Large layout")
            }
            Misfit::SpentOnX => {
                f.write_str("mana spent on X or life paid to activate requires the Large layout")
            }
            Misfit::TokenStack => f.write_str("token stacks require the Large layout"),
            Misfit::BatchedTrigger => f.write_str("batched triggers require the Large layout"),
            Misfit::Commanders => f.write_str("commanders require the Large layout"),
            Misfit::Supplements => f.write_str("Attraction decks require the Large layout"),
            Misfit::DepartedNames => {
                f.write_str("several names of a departed permanent require the Large layout")
            }
            Misfit::Ante => f.write_str("a game for ante requires the Large layout"),
            Misfit::AnteShared => f.write_str("a shared deck can't be played for ante"),
            Misfit::NeedsAnte => {
                f.write_str("a card of the game may be played only in a game for ante")
            }
            Misfit::DeckTooLarge {
                player,
                cards,
                slots,
            } => write!(
                f,
                "player {}'s deck has {cards} cards, more than the {slots} this layout holds",
                player.get()
            ),
            Misfit::PoolTooSmall { slots } => write!(
                f,
                "more tokens and spell copies than the {slots} this layout holds"
            ),
            Misfit::ListTooLong {
                list,
                len,
                capacity,
            } => write!(
                f,
                "{list} holds {len}, more than the {capacity} this layout lets it"
            ),
            Misfit::TooManySeats { seats, room } => write!(
                f,
                "the game seats {seats} players, more than the {room} this layout seats"
            ),
            Misfit::Teams => write!(f, "a game between teams needs the layout that records them"),
            Misfit::TooManyCards { cards, indices } => write!(
                f,
                "the game has {cards} distinct cards, more than the {indices} this layout numbers"
            ),
            Misfit::IndexTooWide { index } => {
                write!(f, "option {index} is past what this layout can name")
            }
            Misfit::ValueOutOfRange {
                quantity,
                value,
                min,
                max,
            } => write!(
                f,
                "{quantity} is {value}, outside the {min}..={max} this layout holds"
            ),
        }
    }
}

impl std::error::Error for Misfit {}

/// The room the queue `field` reads from a `V` has: its type's, so no `V` is made to ask.
fn capacity<V, T: Item, Q: Queue<T>>(_field: impl Fn(&V) -> &Q) -> usize {
    Q::CAPACITY
}

/// Whether a list of `len` fits `capacity`.
pub(crate) fn room(list: &'static str, len: usize, capacity: usize) -> Result<(), Misfit> {
    if len <= capacity {
        Ok(())
    } else {
        Err(Misfit::ListTooLong {
            list,
            len,
            capacity,
        })
    }
}

/// Whether `value` fits in the numeric type `N`.
pub(crate) fn fits_number<N: Number>(quantity: &'static str, value: i64) -> Result<(), Misfit> {
    if N::try_from_i64(value).is_some() {
        Ok(())
    } else {
        Err(Misfit::ValueOutOfRange {
            quantity,
            value,
            min: N::MIN.to_i64(),
            max: N::MAX.to_i64(),
        })
    }
}

/// Whether `derived`'s power and toughness fit layout `M`.
fn fits_derived<L: Layout, M: Layout>(derived: &Derived<L>) -> Result<(), Misfit> {
    fits_number::<M::Pt>("power", derived.power.to_i64())?;
    fits_number::<M::Pt>("toughness", derived.toughness.to_i64())
}

/// Whether `M`'s index can name `index`.
fn named<L: Layout, M: Layout>(index: L::Index) -> Result<(), Misfit> {
    let index: usize = index.into();
    match M::Index::try_from(index) {
        Ok(_) => Ok(()),
        Err(_) => Err(Misfit::IndexTooWide { index }),
    }
}

/// Whether each last-known row fits layout `M`.
fn last_known_fit<L: Layout, M: Layout>(rows: &[LastKnown<L>]) -> Result<(), Misfit> {
    for row in rows {
        row.copiable.fits::<M>()?;
        fits_derived::<L, M>(&row.derived)?;
        row.counters.fits::<M>()?;
        fits_number::<M::Count>("a departed mana value", row.mana_value.to_i64())?;
        fits_number::<M::Count>("the kinds of crewer", row.crewer_kinds.to_i64())?;
        fits_number::<M::Count>("damage taken that turn", row.damage_taken.to_i64())?;
        row.helped.fits::<M>()?;
        M::ChangedNames::keep(row.changed_names.names()).map_err(|_| Misfit::DepartedNames)?;
        let mut names = M::OtherNames::default();
        for &name in row.other_names.numbers() {
            names.push(name).map_err(|_| Misfit::DepartedNames)?;
        }
    }
    Ok(())
}

/// Whether each spell that has left the stack fits `M`, with what is kept of it.
fn departed_spells_fit<L: Layout, M: Layout>(rows: &[DepartedSpell<L>]) -> Result<(), Misfit> {
    for row in rows {
        row.copiable.fits::<M>()?;
        M::ChangedNames::keep(row.changed_names.names()).map_err(|_| Misfit::DepartedNames)?;
        fits_number::<M::Count>("announced X", row.entry.x.to_i64())?;
        fits_number::<M::Count>("kept spell kicks", row.times_kicked.to_i64())?;
        for &share in row.damage_shares.as_slice() {
            fits_number::<M::Count>("kept spell share", share.to_i64())?;
        }
        for memo in row.choices() {
            if let Memo::PaidCounters(kind, _) = memo {
                kind.fits::<M>()?;
            }
            if let Memo::TimesPaid(_, count) | Memo::PaidCounters(_, count) = memo {
                fits_number::<M::Count>("a kept spell's payments", count.to_i64())?;
            }
        }
        room(
            "a kept spell's choices",
            row.choices.len(),
            capacity(|row: &DepartedSpell<M>| &row.choices),
        )?;
        room(
            "a kept spell's targets",
            row.entry.targets.len(),
            capacity(|e: &StackEntry<M>| &e.targets),
        )?;
        if M::Batch::of(row.entry.batch.count(), row.entry.batch.per_member()).is_none() {
            return Err(Misfit::BatchedTrigger);
        }
    }
    Ok(())
}

impl GameTable {
    /// Whether layout `M` seats every player of the table, and its game index numbers every
    /// card of the table, so that a state of `M` may store any of them: asked wherever one is
    /// made.
    pub(crate) fn fits<M: Layout>(&self) -> Result<(), Misfit> {
        let seats = usize::from(self.seats());
        if !State::<M>::KEEPS_COMMAND_ZONE && self.format().losses().commander_damage.is_some() {
            return Err(Misfit::Commanders);
        }
        if !State::<M>::KEEPS_COMMAND_ZONE && self.has_attractions() {
            return Err(Misfit::Supplements);
        }
        self.ante_fits::<M>()?;
        if seats > M::Slot::PLAYERS {
            return Err(Misfit::TooManySeats {
                seats,
                room: M::Slot::PLAYERS,
            });
        }
        if M::Slot::PLAYERS == 2 && self.format().teams() != Teams::None {
            return Err(Misfit::Teams);
        }
        // A second face's name is numbered after the cards, and a permanent keeps the name chosen
        // for it as one of those numbers.
        let numbered = self.names().last().map_or(0, |&last| last + 1);
        let cards = self.len().max(numbered);
        if cards <= M::Card::COUNT {
            Ok(())
        } else {
            Err(Misfit::TooManyCards {
                cards,
                indices: M::Card::COUNT,
            })
        }
    }
}

impl<L: Layout> State<L> {
    /// This game, whose table is `t`, in layout `M` ([`Relayout`]), if `M` holds it
    /// ([`State::fits`]).
    pub fn try_relayout<M: Layout>(&self, t: &GameTable) -> Result<State<M>, Misfit> {
        self.fits::<M>(t)?;
        Ok(self.relayout())
    }

    /// Whether layout `M` holds this game, whose table is `t`: its game index numbers every
    /// card of the table, those no object is yet among them; every object has a slot
    /// there at its place ([`SlotId::to`]); every list fits the room `M` gives it; and every
    /// recorded index is one `M` can name. A game that came from an `M` game always fits.
    ///
    /// Every field of the state is named here, so a new field does not compile until it says
    /// whether it fits, as [`Relayout`] would otherwise panic on it.
    pub fn fits<M: Layout>(&self, t: &GameTable) -> Result<(), Misfit> {
        let State {
            // Each has a slot at its place in `M` ([`State::fits_slots`]).
            objects: _,
            battlefield,
            // One entry per battlefield index: it fits wherever the battlefield does.
            derived: _,
            listening: _,
            replacing: _,
            layer_inputs: _,
            static_rules: _,
            // A library and a graveyard hold only their owner's cards, or a shared one only
            // the shared deck's, so they fit wherever the decks do ([`State::fits_slots`]).
            zones: _,
            players,
            turn: _,
            stack,
            stack_damage,
            captured_words,
            triggers,
            delayed,
            carried_objects: _,
            last_known,
            departed_spells,
            // The stores say for themselves ([`State::stores_fit`]).
            effects: _,
            keyed: _,
            phased_out: _,
            memos: _,
            counters: _,
            player_counters: _,
            // Its holders and places need no room a layout lacks.
            player_marks: _,
            turns_begun: _,
            fired_together: _,
            trackers: _,
            // Its own match says ([`State::pending_fits`]).
            pending: _,
            knowledge: _,
            rng: _,
            repeats: _,
            states_due: _,
            profile: _,
            budgets: _,
            flags: _,
            outcome: _,
            elsewhere,
            grants,
            sideboard_taken: _,
            turn_plan,
            // Asked as a game of its own, below.
            outer: _,
            subgame_turns,
            restarted_turns: _,
            stacked: _,
            // Everyone dealt in has a seat wherever the table fits, which seats them all; and a
            // game in which a player has left seated more than two.
            // Only the starting decks of a restarted game can lack room.
            seating,
            // Its own check says ([`State::command_fits`]).
            command: _,
            // As the ante zone does ([`State::ante_fits`]).
            ante: _,
            base_pt,
            // Asked as a game of its own, below.
            before_cast,
        } = self;
        t.fits::<M>()?;
        self.command_fits::<M>()?;
        self.ante_fits::<M>()?;
        if !M::Outer::SUPPORTED && (self.in_subgame() || subgame_turns.get() != 0) {
            return Err(Misfit::Subgame);
        }
        if let Some(cards) = seating.starting_decks()
            && M::Seating::default().record_starting_decks(cards).is_err()
        {
            return Err(Misfit::StartingDecks);
        }
        if !M::Multiplicity::SUPPORTED && self.has_stacks() {
            return Err(Misfit::TokenStack);
        }
        if let Some(outer) = self.suspended_game() {
            outer.fits::<M>(t)?;
        }
        if let Some(before) = before_cast.get() {
            if !M::Outer::SUPPORTED {
                return Err(Misfit::BeforeCast);
            }
            before.fits::<M>(t)?;
        }
        self.fits_slots::<M>()?;
        for slot in L::Slot::all() {
            let object = self.object(slot);
            if object != &Object::EMPTY {
                if M::Multiplicity::of(object.multiplicity.get()).is_none() {
                    return Err(Misfit::TokenStack);
                }
                fits_number::<M::Count>("marked damage", object.damage().to_i64())?;
                object.counters.fits::<M>()?;
            }
        }
        for (i, &slot) in battlefield.iter().enumerate() {
            room(
                "a blocker's attackers",
                self.object(slot).blocked_attackers().len(),
                crate::object::SlotSet::<M>::CAPACITY,
            )?;
            fits_derived::<L, M>(&self.derived[i])?;
        }
        for &(power, toughness) in base_pt.iter() {
            fits_number::<M::Pt>("base power", power.to_i64())?;
            fits_number::<M::Pt>("base toughness", toughness.to_i64())?;
        }
        let lists = [
            (
                "the battlefield",
                battlefield.len(),
                capacity(|s: &State<M>| &s.battlefield),
            ),
            ("the stack", stack.len(), capacity(|s: &State<M>| &s.stack)),
            (
                "the stack entries with announced damage shares",
                stack_damage.len(),
                capacity(|s: &State<M>| &s.stack_damage),
            ),
            (
                "the stack's captured text changes",
                captured_words.len(),
                capacity(|s: &State<M>| &s.captured_words),
            ),
            (
                "the triggered abilities waiting",
                triggers.len(),
                capacity(|s: &State<M>| &s.triggers),
            ),
            (
                "the delayed triggers",
                delayed.len(),
                capacity(|s: &State<M>| &s.delayed),
            ),
            (
                "the last-known information",
                last_known.len(),
                capacity(|s: &State<M>| &s.last_known),
            ),
            (
                "the spells kept as they left the stack",
                departed_spells.len(),
                capacity(|s: &State<M>| &s.departed_spells),
            ),
            (
                "the effects that reach other zones",
                elsewhere.len(),
                capacity(|s: &State<M>| &s.elsewhere),
            ),
            (
                "the effects that grant abilities",
                grants.rows.len(),
                capacity(|s: &State<M>| &s.grants.rows),
            ),
        ];
        for (list, len, capacity) in lists {
            room(list, len, capacity)?;
        }
        for entry in stack.iter() {
            room(
                "a stack entry's targets",
                entry.targets.len(),
                capacity(|e: &StackEntry<M>| &e.targets),
            )?;
            fits_number::<M::Count>("announced X", entry.x.to_i64())?;
            if let Some(info) = entry.info() {
                fits_number::<M::Count>("trigger amount", info.amount.to_i64())?;
            }
            if M::Spent::of(entry.spent_on_x())
                .and_then(|spent| spent.with_life(entry.life_paid()))
                .is_none()
            {
                return Err(Misfit::SpentOnX);
            }
            if M::Batch::of(entry.batch.count(), entry.batch.per_member()).is_none() {
                return Err(Misfit::BatchedTrigger);
            }
        }
        for tr in triggers.iter() {
            if M::Batch::of(tr.batch.count(), tr.batch.per_member()).is_none() {
                return Err(Misfit::BatchedTrigger);
            }
        }
        let amounts = triggers
            .iter()
            .filter_map(|tr| (!tr.info.awaits_stack_entry()).then_some(tr.info.amount))
            .chain(delayed.iter().map(|tr| tr.info.amount));
        for amount in amounts {
            fits_number::<M::Count>("trigger amount", amount.to_i64())?;
        }
        last_known_fit::<L, M>(last_known.as_slice())?;
        for row in stack_damage.iter() {
            for &share in row.shares.as_slice() {
                fits_number::<M::Count>("announced share", share.to_i64())?;
            }
        }
        departed_spells_fit::<L, M>(departed_spells.as_slice())?;
        turn_plan.fits::<M>()?;
        self.stores_fit::<M>()?;
        self.carried_objects_fit::<M>()?;
        for player in players.iter() {
            fits_number::<M::Life>("life total", player.life.to_i64())?;
            player.mana.fits::<M>()?;
            room(
                "a player's emblems",
                player.emblems.len(),
                capacity(|p: &Player<M>| &p.emblems),
            )?;
            room(
                "a player's mana that remembers its source",
                player.remembered.len(),
                capacity(|p: &Player<M>| &p.remembered),
            )?;
        }
        self.pending_fits::<M>()
    }

    fn pending_fits<M: Layout>(&self) -> Result<(), Misfit> {
        Self::fits_pending::<M>(&self.pending)
    }

    fn fits_pending<M: Layout>(pending: &Pending<L>) -> Result<(), Misfit> {
        match pending {
            Pending::ManaAction(action) => {
                Self::fits_pending::<M>(&action.start.pending())?;
                room(
                    "a mana action's answers",
                    action.record.len(),
                    capacity(|r: &Resolving<M>| &r.record),
                )?;
                for &i in action.record.iter() {
                    named::<L, M>(i)?;
                }
                Ok(())
            }
            Pending::Resolving(paused)
            | Pending::StepActions(paused)
            | Pending::TurnStart(paused)
            | Pending::ReplacingLoss(paused)
            | Pending::Returning(paused)
            | Pending::PlayingLand { paused, .. }
            | Pending::ApplyingLegendRule { paused, .. } => Self::fits_paused::<M>(paused),
            Pending::ReplaceDestruction { chosen } => room(
                "replaced destructions",
                chosen.len(),
                <M::Queue<(M::Slot, crate::pending::SavedBy<M>), 8> as Queue<_>>::CAPACITY,
            ),
            Pending::CombatDamage { lethal, .. } => room(
                "combat damage assignments",
                lethal.len(),
                <M::Queue<crate::pending::LethalAssignment<M>, 32> as Queue<_>>::CAPACITY,
            ),
            Pending::ExactCombatDamage(dividing) => {
                room(
                    "combat damage shares",
                    dividing.shares.len(),
                    <M::Queue<crate::pending::DamageShare<M>, 32> as Queue<_>>::CAPACITY,
                )?;
                fits_number::<M::Count>("remaining combat damage", dividing.remaining.to_i64())?;
                for share in dividing.shares.iter() {
                    fits_number::<M::Count>("assigned combat damage", share.amount.to_i64())?;
                }
                Ok(())
            }
            Pending::Casting(casting) => Self::fits_casting::<M>(casting),
            Pending::ManaType(choice) => {
                fits_number::<M::Mana>("mana type remaining", choice.remaining.to_i64())?;
                fits_number::<M::Mana>("mana type per choice", choice.per_choice.to_i64())?;
                if let Some(p) = choice.production {
                    fits_number::<M::Mana>("mana production multiplier", p.multiplier.to_i64())?;
                    fits_number::<M::Mana>(
                        "mana production type produced",
                        p.type_produced.to_i64(),
                    )?;
                    fits_number::<M::Mana>("mana production any color", p.any_color.to_i64())?;
                    let added_as = p.added_as;
                    fits_number::<M::Mana>(
                        "mana production type produced",
                        added_as.type_produced.to_i64(),
                    )?;
                    for n in (p.fixed.into_iter().chain(p.if_produced)).chain(added_as.if_produced)
                    {
                        fits_number::<M::Mana>("mana production fixed", n.to_i64())?;
                    }
                }
                Ok(())
            }
            Pending::None
            | Pending::PlayOrDraw { .. }
            | Pending::Mulligans
            | Pending::Discard(_)
            | Pending::LegendRule { .. }
            | Pending::EnterPayingLife { .. }
            | Pending::DeclareAttackers { .. }
            | Pending::DeclareBlockers { .. }
            | Pending::AgreeToBlock { .. }
            | Pending::AgreeToAttack { .. }
            | Pending::TurningFaceUp { .. }
            | Pending::OrderEntered { .. }
            | Pending::EnterChoosing { .. }
            | Pending::EnterPaying { .. }
            | Pending::EnterCopying { .. }
            | Pending::ManaColor { .. }
            | Pending::Outlet { .. }
            | Pending::ManaPrice { .. }
            | Pending::Companion { .. }
            | Pending::CommanderColor { .. }
            | Pending::ExileBeforeShuffle { .. }
            | Pending::CompanionPayment { .. }
            | Pending::CancelDelayedPayment { .. }
            | Pending::EndEffectPayment { .. }
            | Pending::UnlockingDoor { .. }
            | Pending::PlottingTop { .. }
            | Pending::PlayingUnder { .. }
            | Pending::ArrangePiles { .. }
            | Pending::CommandZone { .. }
            | Pending::Exert { .. }
            | Pending::Enlist { .. }
            | Pending::PayingPartsToAttack { .. }
            | Pending::PayingPartsToBlock { .. }
            | Pending::KeepTapped { .. }
            | Pending::LimitUntap { .. }
            | Pending::UntapOfType { .. }
            | Pending::ChooseSector { .. }
            | Pending::ChooseProtector { .. } => Ok(()),
            Pending::ColorForLife(paying) => paying.attacking().map_or(Ok(()), |cost| {
                fits_number::<M::Mana>("attack payment mana", cost.generic.to_i64())
            }),
            Pending::PayingToAttack { remaining, .. } => {
                fits_number::<M::Mana>("attack payment mana", remaining.generic.to_i64())
            }
            Pending::PayingToBlock { remaining, .. } => {
                fits_number::<M::Mana>("block payment mana", remaining.generic.to_i64())
            }
        }
    }

    fn fits_casting<M: Layout>(casting: &Casting<L>) -> Result<(), Misfit> {
        fits_number::<M::Count>("replicate payments", casting.replicates.to_i64())?;
        let remaining = match casting.step {
            CastStep::Manual { remaining } => Some(remaining),
            CastStep::PlanAfterMana { cost } => Some(cost),
            CastStep::Outlet { payment, .. } => Some(payment.remaining()),
            CastStep::Replicate { most } => {
                fits_number::<M::Count>("maximum replicate payments", most.to_i64())?;
                return room(
                    "replicate options",
                    most.to_usize().saturating_add(1),
                    <M::Queue<Opt<M>, OPTIONS> as Queue<_>>::CAPACITY,
                );
            }
            CastStep::PayMoreForCounters { most, .. }
            | CastStep::Repeated { most, .. }
            | CastStep::GrantedReplicate { most, .. } => {
                fits_number::<M::Count>("maximum extra payments", most.to_i64())?;
                return room(
                    "extra payment options",
                    most.to_usize().saturating_add(1),
                    <M::Queue<Opt<M>, OPTIONS> as Queue<_>>::CAPACITY,
                );
            }
            CastStep::DivideTotal { most, .. } => {
                fits_number::<M::Count>("maximum divided total", most.to_i64())?;
                return room(
                    "divided total options",
                    most.to_usize(),
                    <M::Queue<Opt<M>, OPTIONS> as Queue<_>>::CAPACITY,
                );
            }
            CastStep::Divide {
                remaining, most, ..
            } => {
                fits_number::<M::Count>("remaining divided share", remaining.to_i64())?;
                fits_number::<M::Count>("maximum divided share", most.to_i64())?;
                return room(
                    "divided share options",
                    most.to_usize(),
                    <M::Queue<Opt<M>, OPTIONS> as Queue<_>>::CAPACITY,
                );
            }
            CastStep::X
            | CastStep::Phyrexian
            | CastStep::ColorForLife
            | CastStep::LifeForLess { .. }
            | CastStep::Modes(_)
            | CastStep::TargetCount
            | CastStep::Target { .. }
            | CastStep::Plan
            | CastStep::Objects(_)
            | CastStep::Splice
            | CastStep::GraveyardType
            | CastStep::Offer
            | CastStep::TargetType
            | CastStep::TargetChooser
            | CastStep::OpponentTarget(_)
            | CastStep::ModeChooser
            | CastStep::OpponentMode(_)
            | CastStep::Reduced
            | CastStep::SpendAnyType
            | CastStep::CostChoice
            | CastStep::GrantedReplicateLife
            | CastStep::AssistHelper
            | CastStep::AssistPay(_)
            | CastStep::Gift => None,
        };
        if let Some(cost) = remaining {
            fits_number::<M::Mana>("remaining mana cost", cost.generic.to_i64())?;
            for symbol in cost.symbols {
                fits_number::<M::Mana>("remaining mana symbols of one kind", symbol.to_i64())?;
            }
            let max = <M::Mana as SymbolCount>::Hybrid::MAX_PER_PAIR;
            for (_, count) in cost.hybrid.pairs() {
                if count > max {
                    return Err(Misfit::ValueOutOfRange {
                        quantity: "remaining hybrid mana cost",
                        value: count.to_i64(),
                        min: 0,
                        max: max.to_i64(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Whether every object of this game has a slot in `M`: a library and a graveyard hold
    /// only their owner's cards, so they fit whenever the decks do.
    fn fits_slots<M: Layout>(&self) -> Result<(), Misfit> {
        let lost = L::Slot::all().find(|&slot| {
            slot.to::<M::Slot>().is_none() && self.objects[slot.index()] != Object::EMPTY
        });
        match lost.map(SlotId::place) {
            None => Ok(()),
            Some(SlotPlace::Deck(player, _)) => Err(Misfit::DeckTooLarge {
                player,
                cards: (0..L::Slot::DECK_SLOTS)
                    .filter(|&i| self.objects[L::Slot::deck(player, i).index()] != Object::EMPTY)
                    .count(),
                slots: M::Slot::DECK_SLOTS,
            }),
            Some(SlotPlace::Pool(_)) => Err(Misfit::PoolTooSmall {
                slots: M::Slot::COUNT - M::Slot::POOL,
            }),
        }
    }

    /// Whether `M` holds a paused resolution: its record and its question.
    fn fits_paused<M: Layout>(paused: &Resolving<L>) -> Result<(), Misfit> {
        room(
            "a paused resolution's answers",
            paused.record.len(),
            capacity(|r: &Resolving<M>| &r.record),
        )?;
        for (answer, hidden) in paused.recorded_answers() {
            if hidden {
                if hidden_pick_of::<L>(answer).is_some_and(|slot| slot.to::<M::Slot>().is_none()) {
                    return Err(Misfit::IndexTooWide {
                        index: answer.into(),
                    });
                }
            } else {
                named::<L, M>(answer)?;
            }
        }
        let Candidates::Options(options) = &paused.question.candidates else {
            return Ok(());
        };
        let listed = capacity(|c: &Candidates<M>| match c {
            Candidates::Options(options) => options,
            Candidates::Objects(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => {
                unreachable!("asked for its type alone")
            }
        });
        room("a decision's options", options.len(), listed)?;
        for option in options.iter() {
            if let &Opt::Trigger(i) | &Opt::Plan(i) = option {
                named::<L, M>(i)?;
            } else if let &Opt::Number(n) = option {
                fits_number::<M::Count>("decision number", n.to_i64())?;
            }
        }
        Ok(())
    }
}
