//! "If damage would be dealt to any creature, you may have that damage dealt to you instead"
//! ([`Rewrite::MayBeDealtToYou`]): the effect, and the question put to its controller.
//!
//! Implements: none. The damage module declares the rule of redirection effects.
//!
//! [`Rewrite::MayBeDealtToYou`]: vellum_card::Rewrite::MayBeDealtToYou

use vellum_card::{DamageMatch, Prompt, Purpose, Rewrite};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::lasting::stored;
use super::{Candidate, Change, Damage, Key, Prevented, ability_of, redirect_next, shown_of};
use crate::bitboard::Bitboard;
use crate::continuous;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Recipient;
use crate::state::{Continuous, DamageEffectAt, ObjectRef, State};
use crate::table::{Capability, GameTable};

/// What the damage of one event has asked its players so far, and what is still to be replaced of it.
pub(super) struct Taking<L: Layout> {
    /// Whether an effect asks such questions now, so that nothing is noted for them otherwise.
    offered: bool,
    /// The effect, by when it began, the permanent asked about and whether the player takes its
    /// damage. All the damage that is dealt at the same time, by however many sources, is one event
    /// here, so one answer is for all that the permanent would be dealt.
    answers: Vec<(u16, ObjectRef<L>, bool)>,
    /// The damage of the event that no replacement effect has been applied to yet: its source, its
    /// recipient and how much it is.
    expected: Vec<(ObjectRef<L>, Recipient<L>, u64)>,
}

impl<L: Layout> Taking<L> {
    pub(super) const NONE: Self = Self {
        offered: false,
        answers: Vec::new(),
        expected: Vec::new(),
    };
}

impl<L: Layout> Prevented<L> {
    /// Keeps what the questions about one event need ([`Prevented::expects`]), if an effect asks any.
    pub(crate) fn ask_to_take(&mut self, s: &State<L>, t: &GameTable) {
        self.taking.offered = is_offered(s, t);
    }

    /// Whether [`Prevented::expects`] notes anything.
    pub(crate) fn asks_to_take(&self) -> bool {
        self.taking.offered
    }

    /// Notes that `source` will deal `amount` damage to `to` in the event, for a question about all the
    /// damage of one recipient. Without it the question counts the damage of one source.
    pub(crate) fn expects(&mut self, source: ObjectRef<L>, to: Recipient<L>, amount: u64) {
        if self.taking.offered {
            self.taking.expected.push((source, to, amount));
        }
    }

    /// Notes that the token `one` was split from the stack `of`, so that what sources are still to deal
    /// to each token of the stack they deal to `one` too.
    pub(crate) fn splits(&mut self, of: ObjectRef<L>, one: ObjectRef<L>) {
        let expected = &mut self.taking.expected;
        for at in 0..expected.len() {
            let (source, to, amount) = expected[at];
            if to == Recipient::Permanent(of) {
                expected.push((source, Recipient::Permanent(one), amount));
            }
        }
    }

    /// Notes that the damage from `source` to `to` is being replaced now.
    pub(crate) fn meets(&mut self, source: ObjectRef<L>, to: Recipient<L>) {
        let expected = &mut self.taking.expected;
        if let Some(at) = (expected.iter()).position(|&(from, on, _)| from == source && on == to) {
            expected.remove(at);
        }
    }
}

/// Starts the effect for the player who controls the spell or ability. Which permanents it is about is
/// asked as each would be dealt damage, since the effect changes no characteristics of any (see
/// CR 611.2c).
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let you = run.resolution().entry.controller();
    let (stored, duration) = stored(run, matching, duration, 0);
    let (game, resolution) = run.resolving();
    let effect = stored.with_words(resolution.kept_words(game)?);
    continuous::start(game, resolution, Continuous::Damage(you, effect), duration)?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// Whether such an effect is in force, so that any damage to a permanent may stop for its question.
/// One AND in a game where no card starts one.
#[inline]
pub(crate) fn is_offered<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    t.can(Capability::MayTakeDamage) && s.has_damage_effects() && some_offers(s, t)
}

#[cold]
#[inline(never)]
fn some_offers<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.damage_effects().any(|at| {
        ability_of(t, at.source, at.effect.face, at.effect.ability)
            .and_then(|ability| ability.damage_change_at(at.effect.part()))
            .is_some_and(|(_, rewrite)| rewrite == Rewrite::MayBeDealtToYou)
    })
}

/// The effect `at`, which is about some damage, or none once its controller has left the game (see
/// CR 614.9). Two players' effects of the same card are shown as two cards, so that the controller of
/// the permanent chooses which player is asked first (see CR 616.1).
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let Some(found) = redirect_next::candidate(s, t, at)? else {
        return Ok(None);
    };
    Ok(Some(Candidate {
        change: Change::MayTake,
        shown: shown_of(s, t, at.source, Some(at.player))?,
        ..found
    }))
}

/// Has all of `p` dealt to the player whom the effect `key` names, if they choose so. The effect has had
/// its one opportunity to affect the damage either way (see CR 614.5), and what they answered holds for
/// the other damage that the same permanent would be dealt at the same time.
pub(super) fn apply<L: Layout>(
    game: &mut Game<'_, L>,
    p: &mut Damage<L>,
    key: Key<L::Slot>,
    counters: &mut Prevented<L>,
) -> Result<(), Full> {
    let (Key::RedirectToPlayer(began, you), Recipient::Permanent(on)) = (key, p.to) else {
        return Ok(());
    };
    // Combat damage to a stack of tokens is one amount for them all, and other damage is what each
    // token is dealt.
    let tokens = if p.combat {
        1
    } else {
        crate::combat::damage::tokens_of(game.state(), on)
    };
    let answered = (counters.taking.answers.iter())
        .find(|&&(effect, about, _)| effect == began && about == on);
    let takes = if let Some(&(.., takes)) = answered {
        takes
    } else {
        let others = (counters.taking.expected.iter()).filter(|&&(_, to, _)| to == p.to);
        let amount = (p.amount.to_u64().saturating_mul(counters.tokens()))
            .saturating_add(others.map(|&(.., amount)| amount).sum())
            .saturating_mul(tokens);
        let takes = asked(game, you, on, amount)?;
        counters.taking.answers.push((began, on, takes));
        takes
    };
    if takes {
        p.to = Recipient::Player(you);
        p.amount = L::Count::try_from_u64(p.amount.to_u64().saturating_mul(tokens))
            .ok_or_else(Full::here)?;
        p.shielded = counters.shielded(p.to);
    }
    Ok(())
}

/// Whether `you` choose to be dealt the `amount` damage that `on` would be dealt. A no, where the run
/// can't stop to ask.
fn asked<L: Layout>(
    game: &mut Game<'_, L>,
    you: crate::ids::Seat,
    on: ObjectRef<L>,
    amount: u64,
) -> Result<bool, Full> {
    if !game.sink.asking.is_open() {
        return Ok(false);
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let count = u16::try_from(amount).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::MayTakeDamage).count(count);
    let question = Decision::options(you, DecisionKind::YesNo, options, prompt)
        .about(Bitboard::single(on.slot));
    let answer = crate::replacement::answer(game.state, game.sink, &question)?;
    Ok(question.candidates.option(answer) == Some(Opt::Yes))
}
