//! The next few damage that is dealt to something else ([`Rewrite::RedirectNext`]): "The next 2
//! damage that a source of your choice would deal to you and/or permanents you control this turn is
//! dealt to any target instead", or "The next 1 damage that would be dealt to this creature this
//! turn is dealt to target creature instead", or the same of the damage to one target creature,
//! dealt to another.
//!
//! Implements: none. The damage module declares the rule of redirection effects.
//!
//! [`Rewrite::RedirectNext`]: vellum_card::Rewrite::RedirectNext

use vellum_card::{DamageMatch, Objects, Players, Recipients, RedirectedAmount};

use super::lasting::stored;
use super::modifiers::redirected_to;
use super::{Applied, Candidate, Change, Damage, Key, Prevented, shown, turn_up_before_damage};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, UnsignedNumber as _};
use crate::replacement::event::{Dealers, Recipient};
use crate::state::{Continuous, DamageEffectAt, State, Subject};
use crate::table::{Capability, GameTable};

/// Starts the redirection of the next `amount` damage about `matching` to the one permanent or
/// player that `to` names now. With `choose_source` its controller chooses the source of the
/// damage first (see [CR 609.7a]): "The source is chosen when the effect is created." What `to` names
/// is not checked again (see CR 608.2b), and only whether damage can be dealt to it matters as the
/// source would deal its damage ([`candidate`]). When `matching` is about the damage to the source of
/// the ability or to a target, the effect keeps that permanent as the object it is, and nothing
/// starts once it has left the battlefield or is an illegal target. It keeps a target player so too.
/// Nor does anything start for "this creature" that has left and would be dealt the damage.
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    (amount, to, choose_source): (RedirectedAmount, Recipients, bool),
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Stop> {
    let amount = match amount {
        RedirectedAmount::Fixed(n) => n,
        // More than 255 damage is redirected as 255: no layout keeps more.
        RedirectedAmount::Of(amount) => {
            u8::try_from(run.scene().amount(*amount)?.to_u64()).unwrap_or(u8::MAX)
        }
    };
    if amount == 0 {
        return Ok(Outcome::NOTHING);
    }
    // "This creature", "target creature" or "enchanted creature": the one permanent it names now.
    let protected = if let Some(Recipients::Permanents(
        one @ (Objects::This | Objects::Target(_) | Objects::AttachedTo),
    )) = matching.to
    {
        // "This" may still name a stack here, and the effect then keeps the whole slot.
        let one = run.permanents(one).slots().one_per_stack().sole();
        let Some(this) = one else {
            return Ok(Outcome::NOTHING);
        };
        Some(Subject::Object(run.state().object_ref(this)))
    } else if let Some(target @ Recipients::Both(Players::Target(_), Objects::Target(_))) =
        matching.to
    {
        let target = named(run, target);
        if target.is_none_or(|target| has_left(run, target)) {
            return Ok(Outcome::NOTHING);
        }
        target
    } else {
        None
    };
    let to_this = matches!(to, Recipients::Permanents(Objects::This));
    let to = named(run, to).filter(|&to| !(to_this && has_left(run, to)));
    let Some(to) = to else {
        return Ok(Outcome::NOTHING);
    };
    let from = if choose_source {
        let source = crate::combat::damage::shields::choose_source(run, &matching.source)?;
        if source.is_none() {
            return Ok(Outcome::NOTHING);
        }
        source
    } else {
        None
    };
    let (stored, duration) = stored(run, matching, duration, 0);
    let (game, resolution) = run.resolving();
    let words = resolution.kept_words(game)?;
    let mut effect = stored.with_words(words).with_from(from).with_left(amount);
    effect = match protected {
        Some(Subject::Object(permanent)) => effect.with_protected(permanent),
        Some(Subject::Player(player)) => effect.with_covered_player(player),
        None => effect,
    };
    continuous::start(game, resolution, Continuous::DamageTo(to, effect), duration)?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// Whether `named` is an object that is no permanent now.
fn has_left<L: Layout>(run: &Run<'_, '_, L>, named: Subject<L>) -> bool {
    matches!(named, Subject::Object(object) if run.state().permanent(object).is_none())
}

/// The one permanent or player that `to` names now, if there is one.
pub(super) fn named<L: Layout>(run: &mut Run<'_, '_, L>, to: Recipients) -> Option<Subject<L>> {
    let operands = to.operands();
    let object =
        (operands.objects).and_then(|&objects| run.scene().objects(objects).one_per_stack().sole());
    let player =
        (operands.players).and_then(|&players| run.scene().players(players).in_seat_order().next());
    match (object, player) {
        (Some(slot), _) => Some(Subject::Object(run.state().object_ref(slot))),
        (None, player) => player.map(Subject::Player),
    }
}

/// What the redirection `key` has the damage dealt to.
pub(super) fn dealt_to<L: Layout>(s: &State<L>, key: Key<L::Slot>) -> Recipient<L> {
    match key {
        Key::Redirect(_, slot) => Recipient::Permanent(s.object_ref(slot)),
        Key::RedirectToPlayer(_, player) => Recipient::Player(player),
        Key::Protection | Key::ShieldCounter | Key::Shield(_) | Key::Ability(..) => {
            unreachable!("only a redirection changes the recipient")
        }
    }
}

/// The redirection `at`, which applies to some damage, or none while damage can't be dealt to what
/// it names (see [CR 614.9]): "If one of those permanents is no longer on the battlefield when the
/// damage would be redirected, or is no longer a battle, creature, or planeswalker when the damage
/// would be redirected, the effect does nothing. If damage would be redirected to or from a player
/// who has left the game, the effect does nothing." Nothing of it is used up then.
///
/// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let (key, chosen) = if let Some(object) = at.to {
        let slot = (s.is_current(object).then_some(object.slot))
            .and_then(|slot| redirected_to(s, slot, true));
        let Some(slot) = slot else {
            return Ok(None);
        };
        (Key::Redirect(at.timestamp, slot), Some(slot))
    } else if s.players().contains(at.player) {
        (Key::RedirectToPlayer(at.timestamp, at.player), None)
    } else {
        return Ok(None);
    };
    Ok(Some(Candidate {
        key,
        change: Change::RedirectNext,
        at: at.at,
        shown: shown(s, t, at.source)?.or(chosen),
    }))
}

/// Has the redirection `candidate` deal as much of `p` as is left of it to what it names, and
/// returns how much `p` still is. The same source deals both parts at the same time. The part that
/// is redirected meets the other effects that would apply to it, among them those of its new
/// recipient, and no effect of `applied` again (see CR 614.5). `counters` keeps it for whoever
/// deals the damage ([`Prevented::take_parted`]). When all of the damage is redirected, `p` is
/// that damage. Damage that would be dealt to the named recipient already stays as it is, and uses
/// the redirection up.
pub(super) fn apply<L: Layout>(
    game: &mut Game<'_, L>,
    p: &mut Damage<L>,
    candidate: Candidate<L::Slot>,
    counters: &mut Prevented<L>,
    applied: &Applied<L>,
) -> Result<L::Count, Full> {
    let to = dealt_to(game.state(), candidate.key);
    let by = (candidate.key, candidate.at);
    let most = counters.not_kept(game.state(), by, p.amount);
    let amount = game.state.redirect_with(candidate.at, most);
    if p.to == to {
        return Ok(p.amount);
    }
    let mut part = Damage {
        to,
        amount,
        shielded: counters.shielded(to),
        ..*p
    };
    if game.table().can(Capability::Morph) {
        turn_up_before_damage(game, &part)?;
    }
    if amount == p.amount {
        *p = part;
        return Ok(amount);
    }
    // Tokens of a stack that deal the damage together: the first of them deal what is redirected,
    // and an effect that adds to what each source deals counts only those that deal some of a part.
    let (dealers, rest) = (p.dealers, p.amount - amount);
    let each = dealers.each(p.amount.to_u64());
    let (first, taken) = (dealers.first(), amount.to_u64());
    part.dealers = Dealers::dividing(taken, each, first);
    counters.of_stack(part.dealers);
    let part = super::rewritten(game, part, counters, applied.clone())?;
    counters.part(part);
    p.dealers = Dealers::dividing(rest.to_u64(), each, first + taken / each);
    counters.of_stack(p.dealers);
    Ok(rest)
}

/// "The next time an instant or sorcery spell would deal damage to you this turn, that spell deals that
/// damage to its controller instead" ([`Rewrite::RedirectNextToController`]): the redirection `at`,
/// whose player `p` would be dealt to, or the same of a source of the controller's choice, whatever it
/// would deal `p` to. None where the source has no controller, or one who has left
/// the game (see CR 614.9).
///
/// [`Rewrite::RedirectNextToController`]: vellum_card::Rewrite::RedirectNextToController
pub(super) fn next_to_controller<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    p: &Damage<L>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let controller = super::source_controller(s, p.source);
    let Some(controller) = controller.filter(|&player| s.players().contains(player)) else {
        return Ok(None);
    };
    Ok(Some(Candidate {
        key: Key::RedirectToPlayer(at.timestamp, controller),
        change: Change::RedirectNextEvent,
        at: at.at,
        shown: shown(s, t, at.source)?,
    }))
}

/// The first two redirections that give the player different choices (see CR 616.1).
pub(super) fn redirections<S: Copy + Eq>(
    found: impl Iterator<Item = Candidate<S>>,
) -> [Option<Candidate<S>>; 2] {
    let mut redirects = found.filter(|c| {
        matches!(
            c.change,
            Change::RedirectTo { .. }
                | Change::RedirectToChosen
                | Change::RedirectToController
                | Change::RedirectToSourceController
                | Change::RedirectNext
                | Change::RedirectNextEvent
                | Change::MayTake
        )
    });
    let redirect = redirects.next();
    // Two effects that send the damage to the same creature give its controller the same choice, and
    // so do two that send it to that controller.
    let other_redirect = redirects.find(|candidate| {
        let to_controller = matches!(
            candidate.change,
            Change::RedirectToController | Change::RedirectToSourceController
        );
        let same_creature = matches!((redirect.map(|first| first.key), candidate.key),
            (Some(Key::Redirect(_, a)), Key::Redirect(_, b)) if a == b);
        let same_player =
            to_controller && redirect.is_some_and(|first| first.change == candidate.change);
        let same_chosen = matches!((redirect, candidate.key),
            (Some(Candidate { key: Key::RedirectToPlayer(_, a), change: Change::RedirectToChosen, .. }),
                Key::RedirectToPlayer(_, b)) if a == b && candidate.change == Change::RedirectToChosen);
        !(same_creature || same_player || same_chosen)
    });
    [redirect, other_redirect]
}

/// Each object in the ordering decision can represent only one effect.
pub(super) fn distinguish_redirects<L: Layout>(
    kinds: &mut [Option<Candidate<L::Slot>>],
    to: Recipient<L>,
) {
    let original = match to {
        Recipient::Permanent(r) => Some(r.slot),
        Recipient::Player(_) => None,
    };
    for i in 0..kinds.len() {
        let Some(Candidate {
            key: Key::Redirect(_, chosen),
            shown,
            ..
        }) = kinds[i]
        else {
            continue;
        };
        let free = |slot| {
            !kinds
                .iter()
                .enumerate()
                .any(|(j, other)| j != i && other.is_some_and(|c| c.shown == Some(slot)))
        };
        if !shown.is_some_and(free)
            && let Some(slot) = [Some(chosen), original]
                .into_iter()
                .flatten()
                .find(|&slot| free(slot))
            && let Some(c) = &mut kinds[i]
        {
            c.shown = Some(slot);
        }
    }
}
