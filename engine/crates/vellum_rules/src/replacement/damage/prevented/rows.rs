//! What an ability of a permanent does for the damage it applied to, kept until all the damage dealt
//! at the same time has been dealt: counters put or removed, and what else follows.
//!
//! Implements: none. Part of the prevention effects that its parent module applies.

use std::num::NonZeroU64;

use vellum_card::AbilityIx;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{CounterChange, Follows, On, Prevented, Removal, Row, Then, lethal_to_each, reflexive};
use crate::PlayerSet;
use crate::card::ObjectAbility;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::state::{CounterKind, ObjectRef};
use crate::zones::tokens::ReadToken;

impl<L: Layout> Prevented<L> {
    /// Adds `amount` damage that `ability` of `on` applied to, preventable or not (see CR 615.12),
    /// with [`Row::lethal`].
    pub(in super::super) fn add(
        &mut self,
        on: ObjectRef<L>,
        ability: ObjectAbility,
        kind: CounterKind,
        (amount, lethal): (L::Count, Option<NonZeroU64>),
    ) -> Result<(), Full> {
        self.row(Row {
            on,
            ability: Some(ability),
            instead: None,
            kind,
            change: CounterChange::Add,
            lethal,
            amount,
        })
    }

    /// Adds `amount` counters of `kind` to put on the permanent `on` instead of as much damage
    /// from each token of the stack that would deal it, by the `ability` of a permanent that `by`
    /// controls. They are put with the counters of the other damage dealt at the same time.
    pub(in super::super) fn instead(
        &mut self,
        on: ObjectRef<L>,
        (by, ability): (Seat, ObjectAbility),
        kind: CounterKind,
        amount: L::Count,
    ) -> Result<(), Full> {
        self.put_by(on, (by, Some(ability)), kind, (amount, None))
    }

    /// Has `you` remove as many counters of `kind` from the permanent `on` as the damage `amount`, from
    /// each token of the stack that would deal it, instead of that damage. All of the damage dealt at
    /// the same time removes them together, as many as there are.
    pub(in super::super) fn remove_instead(
        &mut self,
        on: ObjectRef<L>,
        you: Seat,
        kind: CounterKind,
        amount: L::Count,
    ) -> Result<(), Full> {
        self.row(Row {
            on,
            ability: None,
            instead: Some(you),
            kind,
            change: CounterChange::RemoveThatMany(None),
            lethal: None,
            amount: crate::combat::stacks::scale_damage::<L>(amount, self.tokens),
        })
    }

    /// Adds a row of `amount` counters of `kind`, for each token of the stack that would deal the
    /// damage, that `by` puts on the permanent `on`.
    pub(super) fn put_by(
        &mut self,
        on: ObjectRef<L>,
        (by, ability): (Seat, Option<ObjectAbility>),
        kind: CounterKind,
        (amount, lethal): (L::Count, Option<NonZeroU64>),
    ) -> Result<(), Full> {
        self.row(Row {
            on,
            ability,
            instead: Some(by),
            kind,
            change: CounterChange::Add,
            lethal,
            amount: crate::combat::stacks::scale_damage::<L>(amount, self.tokens),
        })
    }

    /// Adds what `ability` of the permanent in `by` does for the damage `p`, all of which it
    /// prevented.
    pub(in super::super) fn follow(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        follows: Follows,
        p: &super::super::Damage<L>,
    ) -> Result<(), Full> {
        let s = game.state();
        let (by, you) = (s.object_ref(by), s.controller(by));
        let then = match follows {
            Follows::GainLife => Then::GainLife,
            Follows::Tokens(token) => {
                let words = s.words_of(by.slot);
                Then::Create(ReadToken { token, words })
            }
            Follows::Counters(kind) => {
                return self.counters_on_damaged(game, (you, Some(ability)), kind, p);
            }
        };
        self.then((by, you), ability, then, p.amount)
    }

    /// Adds one counter of `kind`, which `ability` of the permanent `by` puts on it for the source
    /// of the damage it applied to, however much that was: one for each token of a stack, as each
    /// is a source. Damage that can't be prevented counts too (see CR 615.12).
    pub(in super::super) fn one(
        &mut self,
        by: ObjectRef<L>,
        ability: ObjectAbility,
        kind: CounterKind,
    ) -> Result<(), Full> {
        let sources = self.tokens.checked_mul(self.sources());
        let sources = sources.and_then(L::Count::try_from_u64);
        self.add(by, ability, kind, (sources.ok_or_else(Full::here)?, None))
    }

    /// The counters stay until [`Prevented::put`], so every simultaneous source finds them.
    /// Damage that can't be prevented counts too (see CR 615.12).
    pub(in super::super) fn remove(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        (kind, removal): (CounterKind, Removal),
        p: &super::super::Damage<L>,
    ) -> Result<(), Full> {
        let (mut amount, combat) = (p.amount, p.combat);
        if removal == Removal::EachPrevented {
            amount = amount.min(self.unclaimed(game.state(), (by, ability), kind));
        }
        let change = match removal {
            Removal::ThatMany(then) => CounterChange::RemoveThatMany(
                then.map(|then| reflexive(game, (by, ability), then, combat)),
            ),
            Removal::ThatManyForTokens(token) => {
                let words = game.state().words_of(by);
                let then = Then::Create(ReadToken { token, words });
                self.for_each_dealt(game, (by, ability), then, (amount, combat))?;
                CounterChange::RemoveThatMany(None)
            }
            Removal::EachPrevented => CounterChange::RemoveThatMany(None),
            Removal::One => CounterChange::RemoveOne,
            Removal::ThatManyForPlayers(kind) => CounterChange::RemoveAndGiveEach(kind),
        };
        self.row(Row {
            on: game.state().object_ref(by),
            ability: Some(ability),
            instead: None,
            kind,
            change,
            lethal: lethal_to_each(game, p),
            amount,
        })
    }

    /// How many of the counters of `kind` on `by` its ability `ability` has not claimed yet for
    /// damage dealt at the same time (see CR 510.2).
    pub(in super::super) fn unclaimed(
        &self,
        s: &State<L>,
        (by, ability): (L::Slot, ObjectAbility),
        kind: CounterKind,
    ) -> L::Count {
        let on = s.object_ref(by);
        let claimed = (self.rows.iter().flatten())
            .filter(|row| row.on == on && row.ability == Some(ability) && row.kind == kind)
            .fold(L::Count::default(), |sum, row| {
                sum.saturating_add(row.amount)
            });
        let held = s.counters_of(by, kind);
        held - held.min(claimed)
    }

    /// Adds `new` to the row of its permanent and ability.
    pub(super) fn row(&mut self, new: Row<L>) -> Result<(), Full> {
        let mut rows = self.rows.as_mut_slice().iter_mut().flatten();
        let key = |row: &Row<L>| (row.on, row.ability, row.instead, row.kind);
        if let Some(row) = rows.find(|row| key(row) == key(&new)) {
            // Removing one counter reads the amount only to find which tokens were dealt it.
            if row.lethal.is_some() || !matches!(row.change, CounterChange::RemoveOne) {
                row.amount = row.amount.checked_add(new.amount).ok_or_else(Full::here)?;
            }
            if let (Some(least), Some(other)) = (&mut row.lethal, new.lethal) {
                *least = other.min(*least);
            }
            return Ok(());
        }
        self.rows.push(Some(new))
    }

    /// Adds `amount` damage that `ability` of the permanent in `by` applied to, for `players` to mill `times` that many cards, or to exile them as `cards` says. Damage that can't be prevented counts too (see
    /// CR 615.12).
    pub(in super::super) fn mill(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        ((players, times), cards): ((PlayerSet, u8), super::super::Taken),
        amount: L::Count,
    ) -> Result<(), Full> {
        let amount = amount.checked_mul(times.into()).ok_or_else(Full::here)?;
        let then = match cards {
            super::super::Taken::Mill { .. } => Then::Mill(players),
            super::super::Taken::MillForCounters(kind) => {
                // Each token of a stack puts as many on itself as the damage it would deal.
                let each = L::Count::try_from_u64(amount.to_u64() / self.sources());
                let each = each.ok_or_else(Full::here)?;
                self.add(game.state().object_ref(by), ability, kind, (each, None))?;
                Then::Mill(players)
            }
            super::super::Taken::ExileTop { .. } => Then::ExileTop(players),
            super::super::Taken::ExileFromGraveyard => Then::ExileFromGraveyard(players),
            super::super::Taken::ExileFromGraveyardOrLose => {
                let (card, face, ability) =
                    crate::replacement::ability_card(game.state(), game.table(), by, ability);
                let on = On {
                    card,
                    face,
                    ability,
                };
                Then::ExileFromGraveyardOrLose(players, on)
            }
        };
        let s = game.state();
        self.then((s.object_ref(by), s.controller(by)), ability, then, amount)
    }

    /// Adds `amount` damage that the permanent `by.0`, which `by.1` controls, would deal to
    /// `player` and that its `ability` applied to, for that player and the controller to each draw
    /// half that many cards, rounded down: one damage draws nothing. Each token of a stack deals
    /// its damage and halves it by an ability of its own. Damage that can't be prevented counts too
    /// (see CR 615.12).
    pub(in super::super) fn draw_half(
        &mut self,
        by: (ObjectRef<L>, Seat),
        ability: ObjectAbility,
        player: Seat,
        amount: L::Count,
    ) -> Result<(), Full> {
        let each = amount.to_u64() / self.sources();
        let half = L::Count::try_from_u64(each / 2 * self.sources()).ok_or_else(Full::here)?;
        if half.is_zero() {
            return Ok(());
        }
        self.then(by, ability, Then::BothDraw(player), half)
    }

    /// Adds `amount` damage from `source` that `ability` of the permanent `by` prevented, for the
    /// source's controller to draw that many cards. Who that is is read now, as the damage is
    /// prevented, and as the source last existed if it has left (see CR 608.2h). The owner of a card
    /// in another zone draws, as it has no controller.
    pub(in super::super) fn source_draws(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        source: ObjectRef<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let s = game.state();
        let player = crate::combat::damage::source_controller(s, source);
        let by = (s.object_ref(by), s.controller(by));
        self.then(by, ability, Then::Draw(player), amount)
    }

    /// Adds `amount` damage that `ability` of the permanent `by` replaced, for its controller to
    /// sacrifice that many permanents.
    pub(in super::super) fn sacrifice(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        (amount, combat): (L::Count, bool),
    ) -> Result<(), Full> {
        self.for_each_dealt(game, (by, ability), Then::Sacrifice, (amount, combat))
    }

    /// Adds `amount` damage that `ability` of the permanent `by` prevented, for the reflexive
    /// ability at `then` of the same face to trigger once for all of it.
    pub(in super::super) fn trigger(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        then: AbilityIx,
        (amount, combat): (L::Count, bool),
    ) -> Result<(), Full> {
        let (on, times) = reflexive(game, (by, ability), then, combat);
        let s = game.state();
        let by = (s.object_ref(by), s.controller(by));
        self.then(by, ability, Then::Trigger(on, times), amount)
    }
}
