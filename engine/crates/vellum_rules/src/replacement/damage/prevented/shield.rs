//! What a shield that is not used up does for the damage it prevented
//! ([`ShieldFilter::Follows`](crate::state::ShieldFilter::Follows)), and the destruction that replaces
//! damage ([`vellum_card::Rewrite::DestroyInsteadOnce`]).
//!
//! Implements: none. Part of the prevention effects that its parent module applies.

use std::num::NonZeroU64;

use super::super::Damage;
use super::{Cards, Follows, Prevented, Then};
use crate::bitboard::Bitboard;
use crate::card::ObjectAbility;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Recipient;
use crate::state::{CounterKind, ObjectRef};
use vellum_card::Regeneration;
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

impl<L: Layout> Prevented<L> {
    /// Adds what a shield of the player `you` does for the damage `p`, all of which it prevented:
    /// once for the damage of every source that would be dealt at that time (see CR 615.5).
    pub(in super::super) fn follow_shield(
        &mut self,
        game: &Game<'_, L>,
        you: Seat,
        follows: Follows,
        p: &Damage<L>,
    ) -> Result<(), Full> {
        let then = match follows {
            Follows::Counters(kind) => {
                return self.counters_on_damaged(game, (you, None), kind, p);
            }
            Follows::GainLife => Then::GainLife,
            // No shield creates tokens: only an ability of a permanent does.
            Follows::Tokens(token) => {
                let words = vellum_card::Words::NONE;
                Then::Create(crate::zones::tokens::ReadToken { token, words })
            }
        };
        self.shield_gain(you, then, p.amount)
    }

    /// Adds `amount`, for each token of the stack that deals the damage, to what `you` get for what
    /// their shields prevented.
    pub(super) fn shield_gain(
        &mut self,
        you: Seat,
        then: Then<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let amount = crate::combat::stacks::scale_damage::<L>(amount, self.tokens);
        let mut cards = self.cards.as_mut_slice().iter_mut().flatten();
        if let Some(row) =
            cards.find(|c| (c.by, c.ability, c.then, c.you) == (None, None, then, you))
        {
            row.amount = row.amount.checked_add(amount).ok_or_else(Full::here)?;
            return Ok(());
        }
        self.cards.push(Some(Cards {
            by: None,
            you,
            ability: None,
            then,
            amount,
        }))
    }

    /// Adds as many counters of `kind` as the damage `p`, which the `ability` of a permanent of the
    /// player `you` prevented, or a shield of theirs with none, to put on what would be dealt it.
    pub(super) fn counters_on_damaged(
        &mut self,
        game: &Game<'_, L>,
        (you, ability): (Seat, Option<ObjectAbility>),
        kind: CounterKind,
        p: &Damage<L>,
    ) -> Result<(), Full> {
        let Recipient::Permanent(on) = p.to else {
            return Ok(());
        };
        self.put_by(
            on,
            (you, ability),
            kind,
            (p.amount, lethal_to_each(game, p)),
        )
    }

    /// Keeps `on`, which an effect destroys instead of its being dealt damage.
    pub(in super::super) fn destroy(&mut self, on: ObjectRef<L>) {
        self.destroyed.push(on);
    }
}

/// How much of the combat damage `p` is lethal to each token of the stack it would be dealt to
/// ([`super::Row::lethal`]). None for other damage, which each token is dealt, and where the
/// recipient is not a stack.
pub(in super::super) fn lethal_to_each<L: Layout>(
    game: &Game<'_, L>,
    p: &Damage<L>,
) -> Option<NonZeroU64> {
    let Recipient::Permanent(on) = p.to else {
        return None;
    };
    let (s, t) = (game.state(), game.table());
    if !L::Multiplicity::SUPPORTED || !p.combat || !s.is_current(on) || s.multiplicity(on.slot) <= 1
    {
        return None;
    }
    let keywords = crate::combat::damage::source_abilities(s, t, p.source).0;
    let deathtouch = keywords.contains(vellum_card::Keywords::DEATHTOUCH);
    NonZeroU64::new(crate::combat::stacks::lethal_per_token(
        s, t, on.slot, deathtouch,
    ))
}

/// Destroys the permanents `destroyed`, all at once as the damage they were to be dealt was (see
/// CR 510.2). One named by two effects is destroyed again if it is still there, so one regeneration
/// shield saves it from only the first.
pub(super) fn destroy<L: Layout>(
    game: &mut Game<'_, L>,
    destroyed: &[ObjectRef<L>],
) -> Result<(), Full> {
    let mut left = destroyed.to_vec();
    while !left.is_empty() {
        let mut now = Bitboard::EMPTY;
        left.retain(|&on| {
            let again = now.contains(on.slot);
            if game.state.permanent(on).is_some() {
                now.insert(on.slot);
            }
            again
        });
        let permanents = game.state.permanents_in(now);
        crate::actions::destroy::destroy_all(game, permanents, Regeneration::Allowed)?;
    }
    Ok(())
}
