//! One life gain event for the lifelink of one source's noncombat damage to several recipients.
//!
//! Implements: none. The damage module declares the lifelink rules.

use vellum_kernel::Number as _;

use super::{Recipient, dealt, dealt_gaining};
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::ObjectRef;

/// The lifelink of one source's damage to several recipients at once, gained as one life gain
/// event ([CR 702.15e]): "If multiple sources with lifelink deal damage at the same time, they
/// cause separate life gain events". One source is one event, however many recipients. Only a
/// game with a card that triggers on gaining life counts the events, so only it keeps the
/// gain for [`OneGain::gain`]; any other gains as each recipient is dealt damage, which leaves
/// the same life total.
///
/// [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
pub(crate) struct OneGain<L: Layout> {
    keeps: bool,
    /// What the source dealt in all, in a game with a card that triggers on "deals N or more
    /// damage" (see CR 510.2).
    total: Option<(Option<ObjectRef<L>>, L::Count)>,
    gain: Option<(Seat, L::Count)>,
}

impl<L: Layout> OneGain<L> {
    #[inline]
    pub(crate) fn new(t: &crate::table::GameTable) -> Self {
        Self {
            keeps: t
                .listens_anywhere()
                .hears(crate::replacement::event::EventKind::LifeGained),
            total: t
                .listens_anywhere()
                .hears(crate::replacement::event::EventKind::DealtTotal)
                .then_some((None, L::Count::ZERO)),
            gain: None,
        }
    }

    /// [`deal`](super::deal)s noncombat damage, keeping its lifelink for [`OneGain::gain`] in a game that
    /// counts life gain events. Returns how much was dealt, and to what, which a replacement
    /// effect may have changed.
    #[inline]
    pub(crate) fn deal(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        let (dealt, to) = if self.keeps {
            self.deal_keeping(game, source, to, amount)?
        } else {
            let (dealt, to, _) = dealt(game, source, to, amount, false, false, None)?;
            (dealt, to)
        };
        if let Some((from, total)) = &mut self.total {
            *from = Some(source);
            *total = total.checked_add(dealt).ok_or_else(Full::here)?;
        }
        Ok((dealt, to))
    }

    #[cold]
    #[inline(never)]
    fn deal_keeping(
        &mut self,
        game: &mut Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
    ) -> Result<(L::Count, Recipient<L>), Full> {
        let (dealt, to, _, lifelink) =
            dealt_gaining::<L, false>(game, source, to, amount, false, false, None)?;
        if let Some(controller) = lifelink {
            let (_, total) = self.gain.get_or_insert((controller, L::Count::ZERO));
            *total = total.checked_add(dealt).ok_or_else(Full::here)?;
        }
        Ok((dealt, to))
    }

    /// Gains the kept lifelink, once, after all the damage is dealt, and offers what the source
    /// dealt in all to the triggers that count it.
    #[inline]
    pub(crate) fn gain(self, game: &mut Game<'_, L>) -> Result<(), Full> {
        if let Some((controller, amount)) = self.gain {
            life::gain(game, controller, amount.to_layout().ok_or_else(Full::here)?)?;
        }
        if let Some((Some(source), total)) = self.total {
            dealt_in_all(game, source, total)?;
        }
        Ok(())
    }
}

/// Offers the noncombat damage `source` dealt at one time to the triggers on "deals N or more
/// damage", in a game with a card that has one: the instruction that dealt it calls this once
/// all of it is dealt.
#[inline]
pub(crate) fn dealt_in_all<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    amount: L::Count,
) -> Result<(), Full> {
    if !(game.table.listens_anywhere()).hears(crate::replacement::event::EventKind::DealtTotal) {
        return Ok(());
    }
    crate::stack::trigger::damage::match_dealt_total(game.state, game.table, source, amount, false)
}
