//! Damage prevented by an ability with an additional effect that counts it: one of the permanent
//! it would be dealt to, which puts that many counters on the permanent
//! ([`Replaced::DamageToThis`]), one of any permanent, which has players mill that many cards
//! ([`Rewrite::PreventAndMill`]), or one of the permanent that would deal it, which has two
//! players draw half that many ([`Rewrite::PreventAndBothDrawHalf`]).
//!
//! Implements: CR 615.5
//!
//! [CR 615.5](https://yawgatog.com/resources/magic-rules/#R6155): "Some prevention effects also
//! include an additional effect, which may refer to the amount of damage that was prevented.
//! The prevention takes place at the time the original event would have happened; the rest of
//! the effect takes place immediately afterward."

use vellum_card::Players;
use vellum_kernel::{Number as _, UnsignedNumber as _};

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

/// What an ability has players do with cards for the damage it prevented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Then {
    /// These players each mill that many, "you" being the permanent's controller.
    Mill(Players),
    /// The permanent's controller and this player each draw that many, which is half the damage.
    BothDraw(Seat),
}

/// The cards that one ability has players mill or draw, for the damage it prevented so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Cards<L: Layout> {
    /// The permanent with the ability, which may leave before the cards are milled or drawn.
    by: ObjectRef<L>,
    /// Its controller.
    you: Seat,
    ability: ObjectAbility,
    then: Then,
    amount: L::Count,
}

/// The counters to put, and the cards to mill or draw, for damage dealt at one time. The damage of several sources is one
/// event (see CR 510.2), so each ability puts one total once all of it has been dealt or
/// prevented ([`Prevented::put`]), and a replacement of counters applies to that total once.
pub(crate) struct Prevented<L: Layout> {
    rows: L::Queue<Option<Row<L>>, MOST>,
    cards: L::Queue<Option<Cards<L>>, MOST>,
    /// The permanents whose shield counters' prevention effect removed a counter for this damage
    /// ([`super::Damage::shielded`]), which a redirection may send more of it to.
    shielded: Bitboard<L::Slot>,
    /// The tokens of the stack that is dealing the damage now, each of which would deal the
    /// amount being replaced, or 1.
    tokens: u64,
    /// The tokens of that stack that deal the amount being replaced together, or 1.
    together: u64,
}

impl<L: Layout> Prevented<L> {
    pub(crate) fn new() -> Self {
        Self {
            rows: Default::default(),
            cards: Default::default(),
            shielded: Bitboard::EMPTY,
            tokens: 1,
            together: 1,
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
        (self.tokens, self.together) = (tokens, 1);
    }

    /// Counts the damage prevented from now on as dealt by `tokens` tokens of a stack together.
    pub(crate) fn of_stack(&mut self, tokens: u64) {
        (self.tokens, self.together) = (1, tokens);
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
        self.then((by, you), ability, Then::Mill(players), amount)
    }

    /// Adds `amount` damage that the permanent `by.0`, which `by.1` controls, would deal to
    /// `player` and that its `ability` applied to, for that player and the controller to each draw
    /// half that many cards, rounded down: one damage draws nothing. Each token of a stack deals
    /// its damage and halves it by an ability of its own. Damage that can't be prevented counts too
    /// (see CR 615.12).
    pub(super) fn draw_half(
        &mut self,
        by: (ObjectRef<L>, Seat),
        ability: ObjectAbility,
        player: Seat,
        amount: L::Count,
    ) -> Result<(), Full> {
        let each = amount.to_u64() / self.together;
        let half = L::Count::try_from_u64(each / 2 * self.together).ok_or_else(Full::here)?;
        if half.is_zero() {
            return Ok(());
        }
        self.then(by, ability, Then::BothDraw(player), half)
    }

    /// Adds `amount` cards, for each token of the stack that deals the damage, to those that
    /// `ability` of the permanent `by.0`, which `by.1` controls, has players mill or draw.
    fn then(
        &mut self,
        (by, you): (ObjectRef<L>, Seat),
        ability: ObjectAbility,
        then: Then,
        amount: L::Count,
    ) -> Result<(), Full> {
        let amount = crate::combat::stacks::scale_damage::<L>(amount, self.tokens);
        let mut cards = self.cards.as_mut_slice().iter_mut().flatten();
        if let Some(row) = cards.find(|c| (c.by, c.ability, c.then) == (by, ability, then)) {
            row.amount = row.amount.checked_add(amount).ok_or_else(Full::here)?;
            return Ok(());
        }
        self.cards.push(Some(Cards {
            by,
            you,
            ability,
            then,
            amount,
        }))
    }

    /// Puts each ability's counters on its permanent, if it is still on the battlefield, and has
    /// the players of each ability that mills or draws cards do so, in turn order (see CR 101.4).
    /// A player who is both of the two who draw draws twice.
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
        for cards in self.cards.iter().flatten() {
            for player in game.state.players_in_turn_order(game.state.players()) {
                let times = match cards.then {
                    Then::Mill(players) => {
                        u8::from(crate::filter::is_for(&players, player, cards.you))
                    }
                    Then::BothDraw(that) => {
                        u8::from(player == cards.you) + u8::from(player == that)
                    }
                };
                for _ in 0..times {
                    game.sink.enter_source(|| cards.by);
                    let done = match cards.then {
                        Then::Mill(_) => {
                            crate::actions::mill::mill(game, player, cards.amount).map(|_| ())
                        }
                        Then::BothDraw(_) => {
                            crate::zones::drawing::draw(game, player, cards.amount)
                        }
                    };
                    game.sink.leave();
                    done?;
                }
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
