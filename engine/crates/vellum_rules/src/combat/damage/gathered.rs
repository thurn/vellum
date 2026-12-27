//! Damage dealt at one time, all of it replaced before any is dealt: while a permanent is dealt
//! damage in place of others ([`vellum_card::Rewrite::DealtTo`]), so that each source's damage to
//! one permanent is one amount, and in a game where a card grants a replacement of damage.
//!
//! Implements: none. Deals damage as its parent module does.
//!
//! "All damage that would be dealt to you and other permanents you control is dealt to this
//! creature instead" sends what one source deals to several recipients to one creature. It is
//! dealt at the same time by the same source, so it is one event for that creature: an ability
//! that triggers on damage triggers once, for all of it, and one shield counter prevents all of
//! it. So all the damage is replaced first, then what each source deals to each recipient is
//! added up, then dealt.
//!
//! "As long as you have 30 or more life, equipped creature has “Prevent all damage that would be
//! dealt to this creature.”" may stop applying as the damage dealt first is lost as life, or begin
//! to as its lifelink is gained. The rest is dealt at the same time, so it meets the replacement
//! effects there were before any of it was dealt.
//!
//! Only a game in which such a permanent is on the battlefield, or with a card that grants such an
//! ability, a replacement of lethal life loss or one of damage that would reduce a life total below
//! a number, does this.

use vellum_kernel::Number as _;

use super::excess::Excess;
use super::life_floor::{self, LifeLoss};
use super::{Recipient, apply, replaced_stacked};
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::{self, Prevented};
use crate::stack::trigger::damage::AtOnce;
use crate::state::ObjectRef;
use crate::table::Capability;

/// What one source deals to one recipient, once replacement and prevention effects applied.
#[derive(Clone, Copy)]
pub(crate) struct Row<L: Layout> {
    pub(crate) source: ObjectRef<L>,
    pub(crate) to: Recipient<L>,
    pub(crate) amount: L::Count,
}

/// The damage of one time, replaced and not yet dealt.
pub(crate) struct Gathered<L: Layout> {
    rows: Vec<Row<L>>,
    prevented: Prevented<L>,
    combat: bool,
}

impl<L: Layout> Gathered<L> {
    /// An empty list where a permanent is now dealt damage in place of others or a card of the
    /// game grants a replacement of damage, or none.
    #[inline]
    pub(crate) fn while_redirecting(game: &Game<'_, L>, combat: bool) -> Option<Box<Self>> {
        if !replacement::may_replace_damage_at_once(game.state(), game.table()) {
            return None;
        }
        Self::gathering(game, combat)
    }

    /// [`Gathered::while_redirecting`] in a game where some permanent may replace damage. Boxed,
    /// so that a game without one carries a null pointer and no list.
    #[cold]
    #[inline(never)]
    fn gathering(game: &Game<'_, L>, combat: bool) -> Option<Box<Self>> {
        let (s, t) = (game.state(), game.table());
        (t.can(Capability::GatherDamage) || replacement::redirects(s, t)).then(|| {
            Box::new(Self {
                rows: Vec::new(),
                prevented: Prevented::new(),
                combat,
            })
        })
    }

    /// Replaces the damage `source` would deal to `to`, `per_token` for each of the `mult`
    /// tokens of a stack, and keeps what is left of it to deal ([`Gathered::deal`]). Returns
    /// how much that is, and to what.
    #[cold]
    #[inline(never)]
    pub(crate) fn add(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        per_token: L::Count,
        mult: u64,
        preventable: bool,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        if !self.combat && preventable {
            super::shared_shield::deal_each(game, to, &mut |game, one| {
                self.add(game, source, one, per_token, mult, true)
                    .map(|_| ())
            })?;
        }
        let shielded = self.prevented.shielded(to);
        let together = Some(&mut self.prevented);
        let replaced = replaced_stacked(
            game,
            source,
            to,
            per_token,
            mult,
            self.combat,
            preventable,
            shielded,
            together,
        )?;
        let (to, amount) = (replaced.to, replaced.amount);
        if amount.is_zero() {
            return Ok((amount, to));
        }
        let mut rows = self.rows.iter_mut();
        if let Some(row) = rows.find(|row| row.source == source && row.to == to) {
            row.amount = row.amount.checked_add(amount).ok_or_else(Full::here)?;
        } else {
            self.rows.push(Row { source, to, amount });
        }
        Ok((amount, to))
    }

    /// See [CR 510.2](https://yawgatog.com/resources/magic-rules/#R5102): "all combat damage that's been assigned is dealt simultaneously."
    /// Keep the damage from each source for its own triggers, but apply the whole life
    /// loss on the first row for each player. Damage from sources with infect gives
    /// poison counters instead (CR 120.3b). What the loss may leave of a life total
    /// ([`life_floor`]) is read here, before any of the damage is dealt.
    fn losses(
        &self,
        game: &mut Game<'_, L>,
        infect_players: u8,
    ) -> Result<Vec<(Seat, LifeLoss<L>)>, Full> {
        let mut totals: Vec<(Seat, LifeLoss<L>)> = Vec::new();
        let floors = game.table.can(Capability::DamageLifeFloor);
        let lethal = (game.table.replaces_any())
            .replaces(crate::replacement::event::ReplacementKind::LethalLifeLoss);
        if !floors && !lethal {
            return Ok(totals);
        }
        for row in &self.rows {
            if let Recipient::Player(player) = row.to {
                let keywords = super::source_abilities(game.state, game.table, row.source).0;
                if !keywords.contains(vellum_card::Keywords::INFECT)
                    && (infect_players & (1 << player.index()) == 0)
                {
                    if let Some((_, total)) = totals.iter_mut().find(|(p, _)| *p == player) {
                        total.amount =
                            (total.amount.checked_add(row.amount)).ok_or_else(Full::here)?;
                    } else {
                        totals.push((player, LifeLoss::of(row.amount)));
                    }
                }
            }
        }
        if floors {
            for (player, total) in &mut totals {
                let gained = self.life_to_gain(game, *player)?;
                total.most = life_floor::most_lost(game, *player, gained)?;
            }
        }
        Ok(totals)
    }

    /// The life `player` gains as all of this damage is dealt: by the lifelink of each source, one
    /// gain for all it deals (see CR 702.15e), and by what was prevented of it
    /// ([`Prevented::life_to_gain`]).
    fn life_to_gain(&self, game: &Game<'_, L>, player: Seat) -> Result<i64, Full> {
        let (s, t) = (game.state(), game.table());
        let mut gains: Vec<(ObjectRef<L>, i64)> = Vec::new();
        for row in &self.rows {
            // A permanent that has left the battlefield is dealt none.
            if matches!(row.to, Recipient::Permanent(r) if s.permanent(r).is_none())
                || super::source_abilities(s, t, row.source).1 != Some(player)
            {
                continue;
            }
            let amount = row.amount.to_i64();
            if let Some((_, total)) = gains.iter_mut().find(|(from, _)| *from == row.source) {
                *total = total.checked_add(amount).ok_or_else(Full::here)?;
            } else {
                gains.push((row.source, amount));
            }
        }
        let mut life = 0_i64;
        let mut gain = |amount, events| {
            let more = replacement::life_to_gain(s, t, player, amount, events)?;
            life = life.checked_add(more).ok_or_else(Full::here)?;
            Ok(())
        };
        for (source, amount) in gains {
            // Each token of an attacking stack is a source of its own.
            let events = if self.combat {
                super::tokens_of(s, source)
            } else {
                1
            };
            gain(amount, i64::try_from(events).map_err(|_| Full::here())?)?;
        }
        for amount in self.prevented.life_to_gain(t, player) {
            gain(amount.to_i64(), 1)?;
        }
        Ok(life)
    }

    /// Deals the damage kept, calling `before` ahead of each source's damage to each recipient
    /// and `dealt` with it after, with the player its lifelink gives life to, whom the caller has
    /// gain it. Then the counters that preventing some of it puts are put.
    #[cold]
    #[inline(never)]
    pub(crate) fn deal<T>(
        &mut self,
        game: &mut Game<'_, L>,
        mut before: impl FnMut(&Game<'_, L>, Row<L>) -> T,
        mut dealt: impl FnMut(&mut Game<'_, L>, Row<L>, Option<Seat>, T) -> Result<(), Full>,
    ) -> Result<(), Full> {
        let infect_players = super::as_counters::infect_players(game)?;
        let mut losses = self.losses(game, infect_players)?;
        for row in std::mem::take(&mut self.rows) {
            let (loss, as_infect) = match row.to {
                Recipient::Player(p) => (
                    losses
                        .iter_mut()
                        .find(|(seat, _)| *seat == p)
                        .map(|(_, total)| std::mem::replace(total, LifeLoss::NONE)),
                    Some(infect_players & (1 << p.index()) != 0),
                ),
                Recipient::Permanent(_) => (None, None),
            };
            let noted = before(game, row);
            let (amount, to, lifelink) = apply::<L, false>(
                game,
                row.source,
                row.to,
                row.amount,
                self.combat,
                loss,
                as_infect,
            )?;
            let row = Row { to, amount, ..row };
            dealt(game, row, lifelink, noted)?;
        }
        std::mem::replace(&mut self.prevented, Prevented::new()).put(game)
    }

    /// Deals the noncombat damage kept, of any number of sources, noting its `excess`, and in
    /// `at_once` what each source deals, which reads the damage dealt before it. Then the
    /// lifelink of each source gives its controller life once, for all it dealt (see CR 702.15e).
    #[cold]
    #[inline(never)]
    pub(crate) fn deal_of_several(
        &mut self,
        game: &mut Game<'_, L>,
        excess: &mut Excess<L>,
        at_once: Option<&mut AtOnce<L>>,
    ) -> Result<(), Full> {
        let at_once = std::cell::RefCell::new(at_once);
        let mut gains: Vec<(ObjectRef<L>, Seat, L::Count)> = Vec::new();
        let noted = std::cell::RefCell::new(excess);
        self.deal(
            game,
            |game, row| {
                if let Some(at_once) = &mut *at_once.borrow_mut() {
                    at_once.before(game.state(), game.table(), row.source, row.to);
                }
                let excess = noted.borrow();
                excess.lethal(game.state(), game.table(), row.source, row.to)
            },
            |game, row, lifelink, lethal| {
                if let Some(at_once) = &mut *at_once.borrow_mut() {
                    at_once.add(game.state, game.table, row.source, row.to, row.amount)?;
                }
                noted.borrow_mut().note(lethal, row.amount, row.to)?;
                let Some(controller) = lifelink else {
                    return Ok(());
                };
                if let Some((.., total)) = gains.iter_mut().find(|(from, ..)| *from == row.source) {
                    *total = total.checked_add(row.amount).ok_or_else(Full::here)?;
                } else {
                    gains.push((row.source, controller, row.amount));
                }
                Ok(())
            },
        )?;
        for (_, controller, amount) in gains {
            life::gain(game, controller, amount.to_layout().ok_or_else(Full::here)?)?;
        }
        Ok(())
    }

    /// Deals the combat damage `assigned`: each source, its recipient, the damage of one of its
    /// tokens and how many tokens it stands for. `note` is called with what each source dealt to
    /// each recipient. Without `keeps_lifelink`, lifelink's life is gained as each is dealt.
    #[cold]
    #[inline(never)]
    pub(crate) fn deal_in_combat(
        &mut self,
        game: &mut Game<'_, L>,
        assigned: impl Iterator<Item = (ObjectRef<L>, Recipient<L>, L::Count, u64)>,
        keeps_lifelink: bool,
        mut note: impl FnMut(ObjectRef<L>, Recipient<L>, L::Count, Option<Seat>) -> Result<(), Full>,
    ) -> Result<(), Full> {
        for (source, to, per_token, mult) in assigned {
            self.add(game, source, to, per_token, mult, true)?;
        }
        self.deal(
            game,
            |_, _| (),
            |game, row, mut lifelink, ()| {
                if !keeps_lifelink && let Some(controller) = lifelink.take() {
                    let life = row.amount.to_layout().ok_or_else(Full::here)?;
                    life::gain(game, controller, life)?;
                }
                note(row.source, row.to, row.amount, lifelink)
            },
        )
    }
}
