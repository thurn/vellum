//! The damage of the next event dealt to something else ([`Rewrite::RedirectNextEvent`]): "The next
//! time damage would be dealt to this creature and/or you this turn, that damage is dealt to any
//! target instead."
//!
//! Implements: none. The damage module declares the rule of redirection effects.
//!
//! [`Rewrite::RedirectNextEvent`]: vellum_card::Rewrite::RedirectNextEvent

use vellum_card::{DamageMatch, Filter, Objects, Players, Recipients};

use super::lasting::stored;
use super::{Candidate, Change, Damage, Key, Prevented, accepts_source, redirect_next};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::{Continuous, DamageEffectAt, State, Subject};
use crate::table::{Capability, GameTable};

/// Starts the redirection of the next damage about `matching` to the one permanent or player that
/// `to` names now. With `choose_source` its controller chooses the source of the damage first (see
/// CR 609.7a). "This creature" is the source of the ability as it is now, and one that left and
/// came back is another object (see CR 400.7). A permanent that has left can't be dealt the damage
/// instead (see CR 614.9), so nothing starts then.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    (to, choose_source): (Recipients, bool),
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Stop> {
    let Some(to) = redirect_next::named(run, to) else {
        return Ok(Outcome::NOTHING);
    };
    if let Subject::Object(object) = to
        && run.state().permanent(object).is_none()
    {
        return Ok(Outcome::NOTHING);
    }
    let this = run.resolution().entry.object();
    let by_this = matching.source == Filter::OneOf(&Objects::This);
    // "The next time target attacking creature would deal combat damage": the effect keeps that
    // object.
    let dealer = if let Filter::OneOf(&dealer) = matching.source
        && !by_this
    {
        Some(dealer)
    } else {
        None
    };
    let from = if choose_source {
        crate::combat::damage::shields::choose_source(run, &matching.source)?
    } else if by_this {
        this
    } else if let Some(dealer) = dealer {
        super::lasting::one_dealer(run, dealer)?
    } else {
        None
    };
    if (choose_source || by_this || dealer.is_some()) && from.is_none() {
        return Ok(Outcome::NOTHING);
    }
    // "... to target creature": the one the effect is about, which may be gone already (see CR
    // 608.2b).
    let protected = match matching.to {
        Some(about @ Recipients::Permanents(Objects::Target(_))) => {
            match redirect_next::named(run, about) {
                Some(Subject::Object(object)) if run.state().permanent(object).is_some() => {
                    Some(object)
                }
                _ => return Ok(Outcome::NOTHING),
            }
        }
        Some(Recipients::Both(_, Objects::This)) => this,
        // "... to this creature": one that has left is another object (see CR 400.7), so nothing
        // starts.
        Some(Recipients::Permanents(Objects::This)) => {
            let Some(here) = this.filter(|&this| run.state().permanent(this).is_some()) else {
                return Ok(Outcome::NOTHING);
            };
            Some(here)
        }
        _ => None,
    };
    let (stored, duration) = stored(run, matching, duration, 0);
    let (game, resolution) = run.resolving();
    let words = resolution.kept_words(game)?;
    let mut effect = stored.with_words(words).with_from(from);
    if let Some(protected) = protected {
        effect = effect.with_protected(protected);
    }
    continuous::start(game, resolution, Continuous::DamageTo(to, effect), duration)?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// The redirection `at` of damage about `matching` if it applies to `p`, or none while damage can't
/// be dealt to what it names ([`redirect_next::candidate`]), and then it waits for later damage. The
/// source its controller chose must still pass the filter it was chosen by (see CR 615.9).
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    matching: &DamageMatch,
    p: &Damage<L>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let you = at.effect.controller;
    let to = match (matching.to, p.to) {
        (None, _) => true,
        (
            Some(Recipients::Players(Players::You) | Recipients::Both(Players::You, _)),
            Recipient::Player(player),
        ) => player == you,
        (
            Some(Recipients::Both(..) | Recipients::Permanents(Objects::Target(_) | Objects::This)),
            Recipient::Permanent(r),
        ) => at.effect.protected() == Some(r) && s.is_current(r),
        // "... to an opponent", any of them: a planeswalker or a creature is none.
        (Some(Recipients::Players(Players::EachOpponent)), Recipient::Player(player)) => {
            s.opponents_of(you).contains(player)
        }
        _ => false,
    };
    let applies = to
        && matching.combat.is_none_or(|combat| combat == p.combat)
        && at.effect.from().is_none_or(|from| from == p.source)
        && (matches!(matching.source, Filter::Any | Filter::OneOf(_))
            || accepts_source(
                s,
                t,
                matching.source,
                p.source,
                you,
                &s.words_by(None, at.effect.words),
            ));
    if !applies {
        return Ok(None);
    }
    Ok(redirect_next::candidate(s, t, at)?.map(|found| Candidate {
        change: Change::RedirectNextEvent,
        ..found
    }))
}

/// Has the redirection `candidate` deal all of `p` to what it names. The other damage dealt at the
/// same time is part of the same event (see CR 510.2), so the redirection stays in force until all of
/// it has been replaced, and `counters` then ends it ([`Prevented::put`]). Damage that would be
/// dealt to the named recipient already stays as it is, and uses the redirection up.
pub(super) fn apply<L: Layout>(
    game: &mut Game<'_, L>,
    p: &mut Damage<L>,
    candidate: Candidate<L::Slot>,
    counters: &mut Prevented<L>,
) -> Result<(), Full> {
    if let Key::Redirect(timestamp, _) | Key::RedirectToPlayer(timestamp, _) = candidate.key {
        counters.used_up(timestamp);
    }
    let to = redirect_next::dealt_to(game.state(), candidate.key);
    if p.to == to {
        return Ok(());
    }
    p.to = to;
    p.shielded = counters.shielded(to);
    if game.table().can(Capability::Morph) {
        super::turn_up_before_damage(game, p)?;
    }
    Ok(())
}
