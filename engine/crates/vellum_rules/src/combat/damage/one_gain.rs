//! One life gain event for the lifelink of one source's noncombat damage to several recipients.
//!
//! Implements: none. The damage module declares the lifelink rules.

use vellum_kernel::reference::Permanents;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::excess::{Excess, Lethal};
use super::{Gathered, Recipient, dealt, dealt_gaining, shared_shield, to_each_token};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::Preventable;
use crate::replacement::Prevented;
use crate::replacement::damage::limited::Dealing;
use crate::replacement::event::{Dealers, EventKind, ReplacementKind};
use crate::stack::trigger::damage::SourceTotal;
use crate::state::ObjectRef;
use crate::table::{Capability, GameTable};

/// The lifelink of one source's damage to several recipients at once, gained as one life gain
/// event ([CR 702.15e]): "If multiple sources with lifelink deal damage at the same time, they
/// cause separate life gain events". One source is one event, however many recipients. Only a
/// game with a card that triggers on gaining life or replaces a life gain counts the events
/// ([`counts_life_gains`]), so only it keeps the gain for [`OneGain::gain`]; any other gains as
/// each recipient is dealt damage, which leaves the same life total.
///
/// [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
pub(crate) struct OneGain<L: Layout> {
    keeps: bool,
    /// What the source dealt in all, in a game with a card that triggers on "deals N or more
    /// damage" or "deals damage to one or more creatures" (see CR 510.2).
    total: Option<SourceTotal<L>>,
    /// Whether a card of the game has such a trigger, so that `total` is kept.
    totals: bool,
    gain: Option<(Seat, L::Count)>,
    /// The damage, replaced but not yet dealt, while a permanent is dealt damage in place of
    /// others.
    gathered: Option<Box<Gathered<L>>>,
    /// What abilities count of the damage they prevented, one total for all of it (see CR 615.5),
    /// while a permanent replaces damage.
    prevented: Option<Box<Prevented<L>>>,
    /// All the damage dealt, to every token of a stack ([`OneGain::dealt`]).
    dealt: L::Count,
    /// The tokens split from a stack that shares a shield which were dealt some of it.
    apart: Bitboard<L::Slot>,
}

/// Deals the damage of one source to one token, and returns how much and to what.
type DealOne<'a, L> = dyn FnMut(
        &mut OneGain<L>,
        &mut Game<'_, L>,
        Recipient<L>,
    ) -> Result<(<L as Layout>::Count, Recipient<L>), Full>
    + 'a;

/// Whether a card of the game tells one life gain event from two of the same total: one that
/// triggers on gaining life, or that replaces a gain, as "you gain that much life plus 1" does.
#[inline]
pub(in crate::combat) fn counts_life_gains(t: &GameTable) -> bool {
    t.listens_anywhere().hears(EventKind::LifeGained)
        || t.replaces_any().replaces(ReplacementKind::LifeGain)
}

impl<L: Layout> OneGain<L> {
    #[inline]
    pub(crate) fn new(game: &Game<'_, L>) -> Self {
        let t = game.table();
        Self {
            keeps: counts_life_gains(t),
            total: None,
            totals: t.listens_anywhere().hears(EventKind::DealtTotal),
            gain: None,
            gathered: None,
            prevented: None,
            dealt: L::Count::ZERO,
            apart: Bitboard::EMPTY,
        }
        .while_replacing(game)
    }

    /// Keeps the lists that a permanent that replaces damage needs, while there may be one.
    #[inline]
    fn while_replacing(self, game: &Game<'_, L>) -> Self {
        // See CR 615.5. A single shield can prevent the simultaneous damage to
        // several recipients and offer its total immediately afterward. A change of the next
        // damage of one source applies to all its recipients too.
        if crate::replacement::may_replace_damage_at_once(game.state(), game.table())
            || game.state().has_damage_effects()
            || game.table().can(Capability::DamagePrevented)
        {
            return self.replacing(game);
        }
        self
    }

    #[cold]
    #[inline(never)]
    fn replacing(self, game: &Game<'_, L>) -> Self {
        Self {
            gathered: Gathered::while_redirecting(game, false),
            prevented: Prevented::while_replacing(game).map(Box::new),
            ..self
        }
    }

    /// Asks how each shield or redirection of a limited amount is shared out among the damage `dealt`
    /// at this time ([`Prevented::share_limited`]), before any of it is dealt.
    #[inline]
    pub(crate) fn share_limited(
        &mut self,
        game: &mut Game<'_, L>,
        preventable: Preventable,
        dealt: &mut dyn Iterator<Item = Dealing<L>>,
    ) -> Result<(), Full> {
        if let Some(gathered) = &mut self.gathered {
            return gathered.share_limited(game, preventable, dealt);
        }
        if let Some(prevented) = &mut self.prevented {
            return prevented.share_limited(game, (false, preventable), dealt);
        }
        Ok(())
    }

    /// [`OneGain::share_limited`], where each of `sources` deals its damage, that of each of its tokens,
    /// to each of the players and permanents.
    #[inline]
    pub(crate) fn share_among(
        &mut self,
        game: &mut Game<'_, L>,
        sources: &[(ObjectRef<L>, L::Count, u64)],
        to: (Option<PlayerSet>, Option<Permanents<L>>),
    ) -> Result<(), Full> {
        if game.state().has_damage_effects() {
            self.share_with_each(game, sources, to)?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn share_with_each(
        &mut self,
        game: &mut Game<'_, L>,
        sources: &[(ObjectRef<L>, L::Count, u64)],
        (players, permanents): (Option<PlayerSet>, Option<Permanents<L>>),
    ) -> Result<(), Full> {
        let s = game.state();
        let mut recipients: Vec<Recipient<L>> = Vec::new();
        for player in s.players_in_turn_order(players.unwrap_or(PlayerSet::NOBODY)) {
            recipients.push(Recipient::Player(player));
        }
        if let Some(mut left) = permanents {
            while let Some(permanent) = s.next_permanent(&mut left) {
                recipients.push(Recipient::Permanent(permanent.into()));
            }
        }
        let mut dealt = sources.iter().flat_map(|&(source, n, tokens)| {
            (recipients.iter()).map(move |&to| (source, to, n, tokens))
        });
        self.share_limited(game, Preventable::Yes, &mut dealt)
    }

    /// Goes on with what was prevented of another source's damage dealt at the same time
    /// ([`OneGain::take_prevented`]).
    #[inline]
    pub(crate) fn after(&mut self, prevented: Option<Box<Prevented<L>>>) {
        if prevented.is_some() {
            self.prevented = prevented;
        }
    }

    /// What was prevented, for a caller that deals the damage of several sources at the same time
    /// and has [`Prevented::put`] done once.
    #[inline]
    pub(crate) fn take_prevented(&mut self) -> Option<Box<Prevented<L>>> {
        self.prevented.take()
    }

    /// Goes on gathering with the damage another source deals at the same time
    /// ([`OneGain::take_gathered`]).
    pub(crate) fn gather_after(&mut self, gathered: Option<Box<Gathered<L>>>) {
        if gathered.is_some() {
            self.gathered = gathered;
        }
    }

    /// The damage gathered, for a caller that deals that of several sources at the same time, in a
    /// game with a card that grants a replacement of damage: none of it is dealt, nor its lifelink
    /// gained, before all of it is replaced ([`Gathered::deal_of_several`]).
    #[inline]
    pub(crate) fn take_gathered(&mut self, t: &GameTable) -> Option<Box<Gathered<L>>> {
        if t.can(Capability::GatherDamage) {
            return self.gathered.take();
        }
        None
    }

    /// What the source dealt in all, where a trigger counts it, for a caller that offers it
    /// ([`dealt_in_all`]) once the gathered damage of several sources is dealt.
    pub(crate) fn take_total(&mut self) -> Option<SourceTotal<L>> {
        self.total.take()
    }

    /// Whether [`OneGain::expects`] notes anything ([`Gathered::asks_to_take`]).
    pub(crate) fn asks_to_take(&self) -> bool {
        (self.gathered.as_ref()).is_some_and(|gathered| gathered.asks_to_take())
    }

    /// Notes damage that [`OneGain::deal_from`] will deal at this time, while damage is gathered
    /// ([`Gathered::expects`]).
    pub(crate) fn expects(
        &mut self,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        tokens: u64,
    ) {
        if let Some(gathered) = &mut self.gathered {
            gathered.expects(source, to, amount, tokens);
        }
    }

    /// What is lethal to `to` before the damage of [`OneGain::deal`], for [`Excess::note`]. While
    /// damage is gathered it is found as it is dealt instead ([`OneGain::gain`]).
    #[inline]
    pub(crate) fn lethal(
        &self,
        excess: &Excess<L>,
        game: &Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
    ) -> Option<Lethal<L>> {
        if self.gathered.is_some() {
            return None;
        }
        excess.lethal(game.state(), game.table(), source, to)
    }

    /// [`deal`](super::deal)s noncombat damage, keeping its lifelink for [`OneGain::gain`] in a game that
    /// counts life gain events. Returns how much was dealt, and to what, which a replacement
    /// effect may have changed. For a stack of tokens that is what each token was dealt, and
    /// [`OneGain::dealt`] is the damage in all.
    #[inline]
    pub(crate) fn deal(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        self.deal_from(game, source, to, amount, 1)
    }

    /// Like [`Self::deal`], with `amount` from each token when a stack deals damage to several
    /// recipients. Count all the sources before a shield prevents part of the damage (see CR 615.7).
    pub(crate) fn deal_from(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        tokens: u64,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        self.deal_apart(
            game,
            (source, Preventable::Yes),
            to,
            &mut |gain, game, one| gain.deal_from(game, source, one, amount, tokens),
        )?;
        let mut dealers = Dealers::ONE;
        let (dealt, to) = if let Some(gathered) = &mut self.gathered {
            gathered.add(game, source, to, amount, tokens, Preventable::Yes)?
        } else if tokens > 1 {
            let together = self.prevented.as_deref_mut();
            let (gained, by) = super::dealt_stacked::<L, false>(
                game, source, to, amount, tokens, false, false, together,
            )?;
            let (dealt, to, _, lifelink) = gained;
            dealers = by;
            self.keep_lifelink(lifelink, to_each_token(game.state(), to, dealt, false))?;
            (dealt, to)
        } else if self.keeps {
            self.deal_keeping(game, source, to, amount, Preventable::Yes)?
        } else {
            let together = self.prevented.as_deref_mut();
            let (dealt, to, _) = dealt(game, source, to, amount, false, false, together)?;
            (dealt, to)
        };
        if self.totals {
            self.add_total(source, to, dealt, dealers)?;
        }
        self.add_dealt(game, to, dealt)?;
        Ok((dealt, to))
    }

    /// [`OneGain::deal`] of damage that can't be prevented ([`DamageInstruction::DealDamageUnpreventable`]),
    /// or one that can't be if a creature would be dealt it.
    /// Its lifelink is always kept for [`OneGain::gain`].
    ///
    /// [`DamageInstruction::DealDamageUnpreventable`]: vellum_card::DamageInstruction::DealDamageUnpreventable
    #[cold]
    #[inline(never)]
    pub(crate) fn deal_unpreventable(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        preventable: Preventable,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        self.deal_apart(game, (source, preventable), to, &mut |gain, game, one| {
            gain.deal_unpreventable(game, source, one, amount, preventable)
        })?;
        let (dealt, to) = if let Some(gathered) = &mut self.gathered {
            gathered.add(game, source, to, amount, 1, preventable)?
        } else {
            self.deal_keeping(game, source, to, amount, preventable)?
        };
        if self.totals {
            self.add_total(source, to, dealt, Dealers::ONE)?;
        }
        self.add_dealt(game, to, dealt)?;
        Ok((dealt, to))
    }

    /// Has `deal` deal the damage to each token that a shield shared with others splits from the
    /// stack `to` ([`shared_shield::deal_each`]), and notes the tokens dealt some. Gathered damage is
    /// split as it is gathered instead ([`Gathered::add`]).
    #[inline]
    fn deal_apart(
        &mut self,
        game: &mut Game<'_, L>,
        from: (ObjectRef<L>, Preventable),
        to: Recipient<L>,
        deal: &mut DealOne<'_, L>,
    ) -> Result<(), Full> {
        if !L::Multiplicity::SUPPORTED || self.gathered.is_some() {
            return Ok(());
        }
        shared_shield::deal_each(game, from, to, &mut |game, one| {
            let (dealt, to) = deal(self, game, one)?;
            if let Recipient::Permanent(token) = to
                && !dealt.is_zero()
            {
                self.apart.insert(token.slot);
            }
            Ok(())
        })
    }

    /// Adds the `dealt` damage of each token of `to`, and what was gathered for tokens split from
    /// it, to [`OneGain::dealt`].
    #[inline]
    fn add_dealt(
        &mut self,
        game: &Game<'_, L>,
        to: Recipient<L>,
        dealt: L::Count,
    ) -> Result<(), Full> {
        let all = to_each_token(game.state(), to, dealt, false);
        self.dealt = self.dealt.checked_add(all).ok_or_else(Full::here)?;
        if L::Multiplicity::SUPPORTED
            && let Some(gathered) = &mut self.gathered
        {
            let apart = gathered.take_apart();
            self.dealt = self.dealt.checked_add(apart).ok_or_else(Full::here)?;
        }
        Ok(())
    }

    /// All the damage dealt so far, "the damage dealt this way" ([`vellum_card::Amount::ThatMany`]).
    /// Each token of a stack is a permanent of its own (see CR 111.1), so the damage to every one
    /// of them counts.
    #[inline]
    pub(crate) fn dealt(&self) -> L::Count {
        self.dealt
    }

    /// Adds `dealt` damage, of the tokens `dealers` of the source's stack, to what it dealt in all.
    #[cold]
    #[inline(never)]
    fn add_total(
        &mut self,
        source: ObjectRef<L>,
        to: Recipient<L>,
        dealt: L::Count,
        dealers: Dealers<L>,
    ) -> Result<(), Full> {
        let total = (self.total).get_or_insert_with(|| SourceTotal::new(source));
        match &self.gathered {
            Some(gathered) => gathered.note_total(total, to, dealt),
            None => total.add(to, dealt, dealers),
        }
    }

    /// [`Gathered::note_parted`], where the damage was gathered, and the tokens split from a stack to
    /// be dealt theirs.
    #[inline]
    pub(crate) fn note_parted(&self, damaged: &mut Bitboard<L::Slot>, players: &mut PlayerSet) {
        if let Some(gathered) = &self.gathered {
            gathered.note_parted(damaged, players);
        }
        *damaged |= self.apart;
    }

    #[cold]
    #[inline(never)]
    fn deal_keeping(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
        preventable: Preventable,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        let together = self.prevented.as_deref_mut();
        let (dealt, to, _, lifelink) = dealt_gaining::<L, false>(
            game,
            source,
            to,
            amount,
            false,
            preventable,
            false,
            together,
        )?;
        self.keep_lifelink(lifelink, to_each_token(game.state(), to, dealt, false))?;
        Ok((dealt, to))
    }

    fn keep_lifelink(&mut self, lifelink: Option<Seat>, dealt: L::Count) -> Result<(), Full> {
        if let Some(controller) = lifelink {
            let (_, total) = self.gain.get_or_insert((controller, L::Count::ZERO));
            *total = total.checked_add(dealt).ok_or_else(Full::here)?;
        }
        Ok(())
    }

    /// Deals the damage that was gathered, noting its `excess`, and keeps its lifelink.
    #[cold]
    #[inline(never)]
    fn deal_gathered(
        &mut self,
        game: &mut Game<'_, L>,
        gathered: &mut Gathered<L>,
        excess: &mut Excess<L>,
    ) -> Result<(), Full> {
        let gain = &mut self.gain;
        let noted = std::cell::RefCell::new(excess);
        gathered.deal(
            game,
            |game, row| {
                let excess = noted.borrow();
                excess.lethal(game.state(), game.table(), row.source, row.to)
            },
            |game, row, lifelink, lethal| {
                noted.borrow_mut().note(lethal, row.amount, row.to)?;
                if let Some(controller) = lifelink {
                    let (_, total) = gain.get_or_insert((controller, L::Count::ZERO));
                    let life = to_each_token(game.state(), row.to, row.amount, false);
                    *total = total.checked_add(life).ok_or_else(Full::here)?;
                }
                Ok(())
            },
        )
    }

    /// Gains the kept lifelink, once, after all the damage is dealt, and offers what the source
    /// dealt in all to the triggers that count it.
    #[inline]
    pub(crate) fn gain(self, game: &mut Game<'_, L>, excess: &mut Excess<L>) -> Result<(), Full> {
        self.gain_from(game, excess, 1)
    }

    /// Each token that dealt damage with lifelink causes one life gain event across all of its
    /// recipients (see CR 702.15e).
    pub(crate) fn gain_from(
        mut self,
        game: &mut Game<'_, L>,
        excess: &mut Excess<L>,
        tokens: u64,
    ) -> Result<(), Full> {
        if let Some(mut gathered) = self.gathered.take() {
            self.deal_gathered(game, &mut gathered, excess)?;
        }
        if let Some(prevented) = self.prevented.take() {
            prevented.put(game)?;
        }
        if let Some((controller, amount)) = self.gain {
            let life = amount.to_layout().ok_or_else(Full::here)?;
            if tokens > 1 {
                let events =
                    L::Count::try_from_u64(tokens.min(amount.to_u64())).ok_or_else(Full::here)?;
                life::gain_apart(game, controller, life, events)?;
            } else {
                life::gain(game, controller, life)?;
            }
        }
        if let Some(total) = self.total {
            dealt_in_all(game, &total)?;
        }
        Ok(())
    }
}

/// Offers the noncombat damage of `total`, what one source dealt at one time, to the triggers on
/// "deals N or more damage" and on "deals damage to one or more creatures", in a game with a card that has one: the instruction that dealt it calls this once
/// all of it is dealt.
#[inline]
pub(crate) fn dealt_in_all<L: Layout>(
    game: &mut Game<'_, L>,
    total: &SourceTotal<L>,
) -> Result<(), Full> {
    if !(game.table.listens_anywhere()).hears(crate::replacement::event::EventKind::DealtTotal) {
        return Ok(());
    }
    crate::stack::trigger::damage::match_dealt_total(game.state, game.table, total, false)
}
