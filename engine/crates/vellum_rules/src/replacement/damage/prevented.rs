//! Damage prevented by an ability with an additional effect that counts it: one of the permanent
//! it would be dealt to, which puts that many counters on the permanent
//! ([`Replaced::DamageToThis`]), or one of any permanent, which has players mill that many cards
//! ([`Rewrite::PreventAndMill`]).
//!
//! Implements: CR 615.5
//!
//! [CR 615.5](https://yawgatog.com/resources/magic-rules/#R6155): "Some prevention effects also
//! include an additional effect, which may refer to the amount of damage that was prevented.
//! The prevention takes place at the time the original event would have happened; the rest of
//! the effect takes place immediately afterward."

use vellum_card::Players;
use vellum_kernel::Number as _;

use super::{Candidate, Change, Key};
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Recipient, ReplacementKind};
use crate::state::{CounterKind, ObjectRef, State};
use crate::table::GameTable;
use crate::zones::counters;

/// The most permanents and abilities that damage dealt at one time is kept for in `Small`; one
/// more makes the game continue in `Large`.
const MOST: usize = 8;

/// The counters one ability of a permanent will put on it, for the damage it prevented so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Row<L: Layout> {
    on: ObjectRef<L>,
    ability: ObjectAbility,
    kind: CounterKind,
    amount: L::Count,
}

/// The cards that one ability has players mill, for the damage it prevented so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Mill<L: Layout> {
    /// The permanent with the ability, which may leave before the cards are milled.
    by: ObjectRef<L>,
    /// Its controller, for whom `players` are read.
    you: Seat,
    ability: ObjectAbility,
    players: Players,
    amount: L::Count,
}

/// The counters to put, and the cards to mill, for damage dealt at one time. The damage of several sources is one
/// event (see CR 510.2), so each ability puts one total once all of it has been dealt or
/// prevented ([`Prevented::put`]), and a replacement of counters applies to that total once.
pub(crate) struct Prevented<L: Layout> {
    rows: L::Queue<Option<Row<L>>, MOST>,
    mills: L::Queue<Option<Mill<L>>, MOST>,
    /// The permanents whose shield counters' prevention effect removed a counter for this damage
    /// ([`super::Damage::shielded`]), which a redirection may send more of it to.
    shielded: Bitboard<L::Slot>,
    /// The tokens of the stack that is dealing the damage now, each of which would deal the
    /// amount being replaced, or 1.
    tokens: u64,
}

impl<L: Layout> Prevented<L> {
    pub(crate) fn new() -> Self {
        Self {
            rows: Default::default(),
            mills: Default::default(),
            shielded: Bitboard::EMPTY,
            tokens: 1,
        }
    }

    /// An empty list where a permanent now replaces damage, or none, so that a game without
    /// such a permanent keeps nothing.
    #[inline]
    pub(crate) fn while_replacing(s: &State<L>) -> Option<Self> {
        s.replacing()
            .is_some_and(|r| r.replaces(ReplacementKind::Damage))
            .then(Self::new)
    }

    /// Counts the damage prevented from now on once for each of `tokens`, which one replacement of
    /// the damage of a stack of tokens stands for.
    pub(crate) fn of_tokens(&mut self, tokens: u64) {
        self.tokens = tokens;
    }

    /// Notes that the shield counters of `on` prevented some of the damage.
    pub(super) fn shield(&mut self, on: ObjectRef<L>) {
        self.shielded.insert(on.slot);
    }

    /// Whether the shield counters of `to` already prevented some of the damage.
    pub(crate) fn shielded(&self, to: Recipient<L>) -> bool {
        matches!(to, Recipient::Permanent(r) if self.shielded.contains(r.slot))
    }

    /// Adds `amount` damage that `ability` of the permanent `on` applied to. Damage that can't
    /// be prevented counts too (see CR 615.12).
    pub(super) fn add(
        &mut self,
        on: ObjectRef<L>,
        ability: ObjectAbility,
        kind: CounterKind,
        amount: L::Count,
    ) -> Result<(), Full> {
        let mut rows = self.rows.as_mut_slice().iter_mut().flatten();
        if let Some(row) = rows.find(|row| (row.on, row.ability) == (on, ability)) {
            row.amount = row.amount.checked_add(amount).ok_or_else(Full::here)?;
            return Ok(());
        }
        self.rows.push(Some(Row {
            on,
            ability,
            kind,
            amount,
        }))
    }

    /// Adds `amount` damage that `ability` of the permanent `by.0`, which `by.1` controls, applied
    /// to, for `players` to mill that many cards. Damage that can't be prevented counts too (see
    /// CR 615.12).
    pub(super) fn mill(
        &mut self,
        (by, you): (ObjectRef<L>, Seat),
        ability: ObjectAbility,
        players: Players,
        amount: L::Count,
    ) -> Result<(), Full> {
        let amount = crate::combat::stacks::scale_damage::<L>(amount, self.tokens);
        let mut mills = self.mills.as_mut_slice().iter_mut().flatten();
        if let Some(mill) = mills.find(|mill| (mill.by, mill.ability) == (by, ability)) {
            mill.amount = mill.amount.checked_add(amount).ok_or_else(Full::here)?;
            return Ok(());
        }
        self.mills.push(Some(Mill {
            by,
            you,
            ability,
            players,
            amount,
        }))
    }

    /// Puts each ability's counters on its permanent, if it is still on the battlefield, and has
    /// the players of each ability that mills cards mill them, in turn order (see CR 101.4).
    #[cold]
    #[inline(never)]
    pub(crate) fn put(self, game: &mut Game<'_, L>) -> Result<(), Full> {
        for row in self.rows.iter().flatten() {
            if let Some(permanent) = game.state.permanent(row.on) {
                // The permanent's own ability puts them, so its controller does (see CR 109.5).
                let by = counters::Putter::effect(game.state.controller(permanent.slot()));
                counters::add(game, permanent, row.kind, row.amount, by)?;
            }
        }
        for mill in self.mills.iter().flatten() {
            let each = game.state.players_in_turn_order(game.state.players());
            for player in each.filter(|&p| crate::filter::is_for(&mill.players, p, mill.you)) {
                game.sink.enter_source(|| mill.by);
                let milled = crate::actions::mill::mill(game, player, mill.amount);
                game.sink.leave();
                milled?;
            }
        }
        Ok(())
    }
}

/// Whether an ability of the permanent `to` puts counters on it for the damage it would be
/// dealt. One test in a game where no permanent replaces damage.
#[inline]
pub(crate) fn puts_counters<L: Layout>(s: &State<L>, t: &GameTable, to: Recipient<L>) -> bool {
    s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Damage))
        && matches!(to, Recipient::Permanent(r) if s.is_current(r) && of(s, t, r).next().is_some())
}

/// The abilities of the permanent `to` that prevent damage to it and put counters on it.
fn of<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    to: ObjectRef<L>,
) -> impl Iterator<Item = (ObjectAbility, &'static Ability, CounterKind)> + 'a {
    let puts = move |slot, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndAddCounters(kind),
        } if slot == to.slot && a.kind() == AbilityKind::Replacement => Some(kind),
        _ => None,
    };
    super::super::replacements(s, t, ReplacementKind::Damage, puts)
        .map(|(_, ability, a, kind)| (ability, a, kind))
}

/// Adds the abilities of the permanent `to` that prevent damage to it and put counters on it.
/// With `prevents` unset the damage can't be prevented, and only the counters are put (see
/// CR 615.12).
#[cold]
#[inline(never)]
pub(super) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    to: ObjectRef<L>,
    prevents: bool,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    for (ability, a, kind) in of(s, t, to) {
        crate::coverage::hit(a);
        add(Candidate {
            key: Key::Ability(to.slot, ability),
            change: Change::PreventForCounters { kind, prevents },
            at: 0,
            shown: Some(to.slot),
        })?;
    }
    Ok(())
}
