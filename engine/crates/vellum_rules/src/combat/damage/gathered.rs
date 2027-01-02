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

use vellum_card::PlayerRules;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::as_counters::{is_dealt_so, players_under};
use super::excess::Excess;
use super::life_floor::{self, LifeLoss};
use super::on_stack::{CombatAssignment, combat_shares};
use super::{Recipient, apply, replaced_stacked, to_each_token};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::rule_change::damage_takes_life;
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::Preventable;
use crate::replacement::damage::limited::Dealing;
use crate::replacement::event::Dealers;
use crate::replacement::{self, Prevented};
use crate::stack::trigger::damage::{AtOnce, SourceTotal};
use crate::state::ObjectRef;
use crate::table::Capability;

/// What one source deals to one recipient, once replacement and prevention effects applied.
#[derive(Clone, Copy)]
pub(crate) struct Row<L: Layout> {
    pub(crate) source: ObjectRef<L>,
    pub(crate) to: Recipient<L>,
    pub(crate) amount: L::Count,
    /// Which tokens of the source's stack deal it.
    pub(crate) dealers: Dealers<L>,
}

/// The damage of one time, replaced and not yet dealt.
pub(crate) struct Gathered<L: Layout> {
    rows: Vec<Row<L>>,
    /// What was dealt to another recipient than the rest of the damage it was part of
    /// ([`vellum_card::Rewrite::RedirectNext`]), which `rows` has too, and how many of them there
    /// were before the last damage was added.
    parted: Vec<Row<L>>,
    before_last: usize,
    /// What was dealt to tokens split from a stack that shares a shield ([`Gathered::take_apart`]).
    apart: L::Count,
    /// Which tokens deal the damage added last to what most of it is dealt to.
    last: Dealers<L>,
    prevented: Prevented<L>,
    combat: bool,
}

/// Deals `damage`, to which every replacement and prevention effect has applied, for a caller that
/// gathers none: part of the damage of one source that goes to another recipient than the rest.
pub(crate) fn deal_replaced<L: Layout>(
    game: &mut Game<'_, L>,
    damage: &replacement::Damage<L>,
) -> Result<(), Full> {
    let (source, to, amount) = (damage.source, damage.to, (damage.amount, damage.dealers));
    apply::<L, true>(game, source, to, amount, damage.combat, None, None).map(|_| ())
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
            let mut prevented = Prevented::new(s);
            prevented.ask_to_take(s, t);
            Box::new(Self {
                rows: Vec::new(),
                parted: Vec::new(),
                before_last: 0,
                apart: L::Count::ZERO,
                last: Dealers::ONE,
                prevented,
                combat,
            })
        })
    }

    /// Whether [`Gathered::expects`] notes anything: while a player may be dealt damage in place of a
    /// creature.
    pub(crate) fn asks_to_take(&self) -> bool {
        self.prevented.asks_to_take()
    }

    /// Notes that each of the `tokens` tokens of `source` will deal `per_token` damage to `to` at this
    /// time ([`Gathered::add`]), for a question about all the damage that a permanent is dealt then
    /// ([`vellum_card::Rewrite::MayBeDealtToYou`]).
    pub(crate) fn expects(
        &mut self,
        source: ObjectRef<L>,
        to: Recipient<L>,
        per_token: L::Count,
        tokens: u64,
    ) {
        let amount = per_token.to_u64().saturating_mul(tokens);
        self.prevented.expects(source, to, amount);
    }

    /// Asks how each shield or redirection of a limited amount is shared out among the damage `dealt`
    /// at this time ([`Prevented::share_limited`]), before any of it is added.
    pub(crate) fn share_limited(
        &mut self,
        game: &mut Game<'_, L>,
        preventable: Preventable,
        dealt: &mut dyn Iterator<Item = Dealing<L>>,
    ) -> Result<(), Full> {
        (self.prevented).share_limited(game, (self.combat, preventable), dealt)
    }

    /// Replaces the damage `source` would deal to `to`, `per_token` for each of the `mult`
    /// tokens of a stack, and keeps what is left of it to deal ([`Gathered::deal`]). Returns
    /// how much that is, and to what: all of it with what most of it is dealt to, where part of it
    /// goes to another recipient ([`Gathered::note_total`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn add(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        per_token: L::Count,
        mult: u64,
        preventable: Preventable,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        if !self.combat {
            super::shared_shield::deal_each(game, (source, preventable), to, &mut |game, one| {
                if let (Recipient::Permanent(of), Recipient::Permanent(one)) = (to, one) {
                    self.prevented.splits(of, one);
                    self.prevented.takes_its_share(source, to);
                }
                let (dealt, to) = self.add(game, source, one, per_token, mult, preventable)?;
                if dealt.is_zero() {
                    return Ok(());
                }
                self.apart = self.apart.checked_add(dealt).ok_or_else(Full::here)?;
                self.parted.push(Row {
                    source,
                    to,
                    amount: dealt,
                    dealers: self.last,
                });
                Ok(())
            })?;
        }
        self.prevented.meets(source, to);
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
        self.keep_replaced(replaced)
    }

    /// How much of the damage added since the last call is dealt to tokens that were split from the
    /// stack it was added for, which [`Gathered::add`] doesn't return.
    pub(crate) fn take_apart(&mut self) -> L::Count {
        std::mem::replace(&mut self.apart, L::Count::ZERO)
    }

    /// Keeps the main and redirected parts of one replacement.
    fn keep_replaced(
        &mut self,
        replaced: replacement::Damage<L>,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        let source = replaced.source;
        let (mut to, mut amount) = (replaced.to, replaced.amount);
        let dealers = replaced.dealers;
        self.last = dealers;
        self.keep(Row {
            source,
            to,
            amount,
            dealers,
        })?;
        self.before_last = self.parted.len();
        for part in self.prevented.take_parted() {
            let row = Row {
                source: part.source,
                to: part.to,
                amount: part.amount,
                dealers: part.dealers,
            };
            self.keep(row)?;
            self.parted.push(row);
            if amount.is_zero() {
                to = row.to;
                self.last = row.dealers;
            }
            amount = amount.checked_add(row.amount).ok_or_else(Full::here)?;
        }
        Ok((amount, to))
    }

    /// Keeps `row` to deal, with what the same source deals to the same recipient.
    fn keep(&mut self, new: Row<L>) -> Result<(), Full> {
        if new.amount.is_zero() {
            return Ok(());
        }
        let mut rows = self.rows.iter_mut();
        if let Some(row) = rows.find(|row| row.source == new.source && row.to == new.to) {
            row.amount = row.amount.checked_add(new.amount).ok_or_else(Full::here)?;
            row.dealers = row.dealers.joined(new.dealers, row.amount.to_u64());
        } else {
            self.rows.push(new);
        }
        Ok(())
    }

    /// Notes in `total` the `dealt` damage of one source that was added last, `to` being what
    /// most of it is dealt to ([`Gathered::add`]).
    pub(crate) fn note_total(
        &self,
        total: &mut SourceTotal<L>,
        to: Recipient<L>,
        dealt: L::Count,
    ) -> Result<(), Full> {
        let mut rest = dealt;
        for row in &self.parted[self.before_last..] {
            if row.to != to {
                total.add(row.to, row.amount, row.dealers)?;
                rest -= row.amount;
            }
        }
        total.add(to, rest, self.last)
    }

    /// Notes the players and the permanents dealt part of some damage while the rest of it was
    /// dealt to another recipient.
    pub(crate) fn note_parted(&self, damaged: &mut Bitboard<L::Slot>, players: &mut PlayerSet) {
        for row in &self.parted {
            match row.to {
                Recipient::Player(player) => players.insert(player),
                Recipient::Permanent(permanent) => damaged.insert(permanent.slot),
            }
        }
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
                let mut gained = 0_i64;
                for gainer in game.state.sharing_totals(*player).in_seat_order() {
                    let life = self.life_to_gain(game, gainer)?;
                    gained = gained.checked_add(life).ok_or_else(Full::here)?;
                }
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
        let mut gains: Vec<(ObjectRef<L>, i64, u64)> = Vec::new();
        for row in &self.rows {
            // A permanent that has left the battlefield is dealt none.
            if matches!(row.to, Recipient::Permanent(r) if s.permanent(r).is_none())
                || super::source_abilities(s, t, row.source).1 != Some(player)
            {
                continue;
            }
            let amount = to_each_token(s, row.to, row.amount, self.combat).to_i64();
            let tokens = row.dealers.tokens();
            if let Some((_, total, events)) =
                gains.iter_mut().find(|(from, ..)| *from == row.source)
            {
                *total = total.checked_add(amount).ok_or_else(Full::here)?;
                *events = (*events).max(tokens);
            } else {
                gains.push((row.source, amount, tokens));
            }
        }
        // The lifelink of combat damage is no spell's or ability's doing.
        let resolving = game.sink.resolving_for == Some(player);
        let mut life = 0_i64;
        let mut gain = |own, amount, events| {
            let more = replacement::life_to_gain(s, t, player, own, amount, events)?;
            life = life.checked_add(more).ok_or_else(Full::here)?;
            Ok(())
        };
        for (source, amount, dealers) in gains {
            // Each token of an attacking stack is a source of its own.
            let events = if self.combat {
                super::tokens_of(s, source)
            } else {
                dealers
            };
            gain(
                resolving,
                amount,
                i64::try_from(events).map_err(|_| Full::here())?,
            )?;
        }
        for amount in self.prevented.life_to_gain(t, player) {
            // By the ability of theirs that prevented the damage.
            gain(true, amount.to_i64(), 1)?;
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
        // Who is dealt damage as though its source had infect, and whose creatures as though it had
        // wither, before any of it is dealt.
        let infect_players = players_under(game, PlayerRules::DAMAGE_AS_INFECT)?;
        let wither_players = players_under(game, PlayerRules::DAMAGE_AS_WITHER)?;
        let mut losses = self.losses(game, infect_players)?;
        for row in std::mem::take(&mut self.rows) {
            let (loss, as_though) = match row.to {
                Recipient::Player(p) => (
                    losses
                        .iter_mut()
                        .find(|(seat, _)| *seat == p)
                        .map(|(_, total)| std::mem::replace(total, LifeLoss::NONE)),
                    Some(infect_players & (1 << p.index()) != 0),
                ),
                Recipient::Permanent(_) => {
                    let withers = is_dealt_so(game.state, wither_players, row.to);
                    (None, Some(withers))
                }
            };
            let noted = before(game, row);
            let hit = (row.source, row.to, (row.amount, row.dealers));
            let mut apply = |game: &mut Game<'_, L>| {
                let (source, to, amount) = hit;
                apply::<L, false>(game, source, to, amount, self.combat, loss, as_though)
            };
            let (amount, to, lifelink) = match row.to {
                Recipient::Player(player) if loss.is_some() && game.state.shares_totals() => {
                    beside_teammates(game, player, &mut losses, &mut apply)?
                }
                Recipient::Player(_) | Recipient::Permanent(_) => apply(game)?,
            };
            let row = Row { to, amount, ..row };
            dealt(game, row, lifelink, noted)?;
        }
        let next = Prevented::new(game.state());
        std::mem::replace(&mut self.prevented, next).put(game)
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
        let mut gains: Vec<(ObjectRef<L>, Seat, L::Count, u64)> = Vec::new();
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
                let life = to_each_token(game.state, row.to, row.amount, false);
                let tokens = row.dealers.tokens();
                if let Some((.., total, events)) =
                    gains.iter_mut().find(|(from, ..)| *from == row.source)
                {
                    *total = total.checked_add(life).ok_or_else(Full::here)?;
                    *events = (*events).max(tokens);
                } else {
                    gains.push((row.source, controller, life, tokens));
                }
                Ok(())
            },
        )?;
        for (_, controller, amount, tokens) in gains {
            let life = amount.to_layout().ok_or_else(Full::here)?;
            let events = tokens.min(amount.to_u64());
            if events > 1 {
                let events = L::Count::try_from_u64(events).ok_or_else(Full::here)?;
                life::gain_apart(game, controller, life, events)?;
            } else {
                life::gain(game, controller, life)?;
            }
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
        assigned: impl Iterator<Item = CombatAssignment<L>> + Clone,
        keeps_lifelink: bool,
        mut note: impl FnMut(
            ObjectRef<L>,
            Recipient<L>,
            (L::Count, Dealers<L>),
            Option<Seat>,
        ) -> Result<(), Full>,
    ) -> Result<(), Full> {
        if L::Multiplicity::SUPPORTED && self.asks_to_take() {
            let shares = combat_shares(game, assigned)?;
            for hit in &shares {
                self.prevented
                    .expects(hit.source, hit.to, hit.amount.to_u64());
            }
            let mut dealt = shares.iter().map(|hit| (hit.source, hit.to, hit.amount, 1));
            self.share_limited(game, Preventable::Yes, &mut dealt)?;
            for mut hit in shares {
                self.prevented.meets(hit.source, hit.to);
                hit.shielded = self.prevented.shielded(hit.to);
                self.prevented.of_stack(hit.dealers);
                let replaced = replacement::damage(game, hit, Some(&mut self.prevented))?;
                self.keep_replaced(replaced)?;
            }
            self.prevented.of_tokens(1);
        } else {
            if self.asks_to_take() {
                for (source, to, per_token, mult) in assigned.clone() {
                    self.expects(source, to, per_token, mult);
                }
            }
            self.share_limited(game, Preventable::Yes, &mut assigned.clone())?;
            for (source, to, per_token, mult) in assigned {
                self.add(game, source, to, per_token, mult, Preventable::Yes)?;
            }
        }
        self.deal(
            game,
            |_, _| (),
            |game, row, mut lifelink, ()| {
                if !keeps_lifelink && let Some(controller) = lifelink.take() {
                    let life = row.amount.to_layout().ok_or_else(Full::here)?;
                    life::gain(game, controller, life)?;
                }
                note(row.source, row.to, (row.amount, row.dealers), lifelink)
            },
        )
    }
}

/// Deals `player` damage with `apply`, where teammates who share their life total are dealt some in
/// the same event (see [CR 810.9]): "The result is applied to the team's shared life total." `losses`
/// holds what each of them is yet to lose. What replaces a loss that would leave the total at 0 or
/// less counts theirs, and if it applies they lose nothing more. What `player` loses is no longer
/// theirs to lose where an ability keeps the total from falling below a number.
///
/// [CR 810.9]: https://yawgatog.com/resources/magic-rules/#R8109
#[cold]
#[inline(never)]
fn beside_teammates<L: Layout, T>(
    game: &mut Game<'_, L>,
    player: Seat,
    losses: &mut [(Seat, LifeLoss<L>)],
    apply: &mut dyn FnMut(&mut Game<'_, L>) -> Result<T, Full>,
) -> Result<T, Full> {
    let teammates = game.state.teammates_of(player);
    let yet = (losses.iter())
        .filter(|&&(seat, _)| {
            teammates.contains(seat) && damage_takes_life(game.state, game.table, seat)
        })
        .try_fold(0_i64, |sum, (_, loss)| {
            sum.checked_add(loss.amount.to_i64())
        })
        .ok_or_else(Full::here)?;
    let life = |game: &Game<'_, L>| game.state().player(player).life().to_i64();
    let had = life(game);
    game.sink.teammates_lose = yet;
    let done = apply(game);
    let replaced = std::mem::take(&mut game.sink.teammates_lose) != yet;
    let done = done?;
    let lost = had.saturating_sub(life(game)).max(0);
    for (seat, loss) in losses {
        if teammates.contains(*seat) {
            if replaced {
                *loss = LifeLoss::NONE;
            }
            loss.most = loss.most.map(|most| most.saturating_sub(lost).max(0));
        }
    }
    Ok(done)
}
