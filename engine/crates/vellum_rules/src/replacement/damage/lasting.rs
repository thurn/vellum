//! Damage replacements that a resolved spell or ability started, for as long as it said: "until
//! your next turn, if a source would deal damage to that player or a permanent that player
//! controls, it deals double that damage instead."
//!
//! Implements: none. The damage module applies them with the other replacements of damage.

use vellum_card::{DamageMatch, Filter, Objects, Players, Recipients, Rewrite};

use vellum_kernel::filter::Evaluate as _;

use super::modifiers::redirected_to;
use super::{
    Candidate, Change, Damage, Key, ability_of, accepts_source, by_maker, destroy_next, may_take,
    redirect_all, redirect_event, redirect_next, shown, to_controller,
};
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, UnsignedNumber as _};
use crate::replacement::event::Recipient;
use crate::state::{Continuous, DamageEffect, DamageEffectAt, ObjectRef, State, Subject};
use crate::table::GameTable;
use crate::{bitboard::Bitboard, continuous};

/// [`Effect::ReplaceDamage`](vellum_card::Effect::ReplaceDamage): starts the effect on each player
/// the instruction names now. The permanents those players control are not fixed: whoever
/// controls a permanent as it would be dealt damage is asked then, since the effect changes
/// neither the characteristics nor the control of any object (see [CR 611.2c]). An effect on
/// damage to any permanent or player, or to any player or a permanent of a kind, is kept once, on the player who controls the spell or
/// ability. An amount it adds is read now, and adding 0 starts nothing. An effect on what one object
/// deals ([`Filter::OneOf`]) keeps that object.
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[allow(clippy::too_many_lines, reason = "one step for each change of damage")]
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    rewrite: Rewrite,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Stop> {
    if let Rewrite::DealtTo(to) = rewrite {
        return Ok(redirection(run, matching, to, duration)?);
    }
    if let Rewrite::DealtToPlayer(whom) = rewrite {
        return Ok(to_player(run, matching, whom, duration)?);
    }
    if let Rewrite::RedirectAllFrom { to } = rewrite {
        return redirect_all::instruction(run, matching, to, duration);
    }
    if let Rewrite::RedirectNext {
        amount,
        to,
        choose_source,
    } = rewrite
    {
        let next = (amount, to, choose_source);
        return redirect_next::instruction(run, matching, next, duration);
    }
    if let Rewrite::RedirectNextEvent { to, choose_source } = rewrite {
        return redirect_event::instruction(run, matching, (to, choose_source), duration);
    }
    let of_that_source = matches!(
        rewrite,
        Rewrite::MultiplyNext {
            by: Objects::Those,
            ..
        }
    );
    if let Rewrite::MultiplyNext { by, .. } = rewrite
        && !of_that_source
    {
        return Ok(of_next_damage(run, matching, by, duration)?);
    }
    if let Rewrite::MayBeDealtToYou = rewrite {
        return Ok(may_take::instruction(run, matching, duration)?);
    }
    if let Rewrite::DestroyInsteadOnce = rewrite {
        return destroy_next::instruction(run, matching, duration);
    }
    let players = match matching.to {
        _ if matching.players_and_kind().is_some() => Players::You,
        Some(Recipients::Players(players) | Recipients::Both(players, _)) => players,
        // "To a creature", whoever controls it, or to anything.
        None | Some(Recipients::Permanents(Objects::All { .. })) => Players::You,
        Some(
            Recipients::Permanents(_)
            | Recipients::AttackedBy(_)
            | Recipients::PlayersWho(..)
            | Recipients::RandomOpponent
            | Recipients::TargetAndCreatures(_),
        ) => {
            return Ok(Outcome::NOTHING);
        }
    };
    let plus = if let Rewrite::PlusAmount(amount) = rewrite {
        let plus = run.scene().amount(*amount)?.to_u64();
        if plus == 0 {
            return Ok(Outcome::NOTHING);
        }
        u16::try_from(plus).map_err(|_| Full::here())?
    } else {
        0
    };
    // "Each time target permanent would deal damage": the effect keeps that object, since no target
    // is known as damage is dealt later. With none on the battlefield, nothing starts.
    let from = if let Filter::OneOf(&dealer) = matching.source {
        let found = match one_dealer(run, dealer)? {
            Some(permanent) => Some(permanent),
            None if rewrite == Rewrite::RedirectAllToController => one_spell(run, dealer)?,
            None => None,
        };
        let Some(dealer) = found else {
            return Ok(Outcome::NOTHING);
        };
        Some(dealer)
    } else if let Rewrite::RedirectNextToController {
        choose_source: true,
    }
    | Rewrite::AlsoDealtToController = rewrite
    {
        // See CR 609.7a: "The source is chosen when the effect is created."
        let Some(source) = crate::combat::damage::shields::choose_source(run, &matching.source)?
        else {
            return Ok(Outcome::NOTHING);
        };
        Some(source)
    } else if of_that_source {
        // "That source", which an instruction before had them choose.
        let Some(source) = run.damage_source() else {
            return Ok(Outcome::NOTHING);
        };
        Some(source)
    } else {
        None
    };
    let (stored, duration) = stored(run, matching, duration, plus);
    let mut stored = stored.with_from(from);
    // None of them is about its controller, so it goes on once that player has left the game.
    let among_permanents = matches!(matching.to, Some(Recipients::Permanents(_)));
    let of_chosen_source = matches!(
        rewrite,
        Rewrite::RedirectNextToController {
            choose_source: true
        }
    );
    if matches!(rewrite, Rewrite::SetDamage(_))
        || among_permanents
        || of_chosen_source
        || of_that_source
        || rewrite == Rewrite::RedirectAllToController && matching.to.is_none()
    {
        stored = stored.with_everyones();
    }
    if matches!(
        rewrite,
        Rewrite::AlsoDealtToController | Rewrite::RemoveCountersInstead(_)
    ) {
        let entry = &run.resolution().entry;
        let Some(maker) = entry.spell().or_else(|| entry.object()) else {
            return Ok(Outcome::NOTHING);
        };
        stored = stored.with_maker(maker);
    }
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let effect = stored.with_words(resolution.kept_words(game)?);
        continuous::start(
            game,
            resolution,
            Continuous::Damage(player, effect),
            duration,
        )?;
    }
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// The one permanent that `dealer` names now, whose damage an effect is about, or none.
pub(super) fn one_dealer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    dealer: Objects,
) -> Result<Option<ObjectRef<L>>, Full> {
    let Some(dealer) = run.permanents(dealer).slots().sole() else {
        return Ok(None);
    };
    // One token of a stack of equal ones (see CR 115.1).
    let game = run.game();
    let one = crate::zones::tokens::stack::split_one(game.state, game.sink, dealer)?;
    Ok(Some(game.state.object_ref(one)))
}

/// The one spell that `dealer` names now, whose damage an effect is about, or none. Of several equal
/// copies of a spell it is one.
#[cold]
#[inline(never)]
fn one_spell<L: Layout>(
    run: &mut Run<'_, '_, L>,
    dealer: Objects,
) -> Result<Option<ObjectRef<L>>, Full> {
    let Some(spell) = run.scene().objects(dealer).sole() else {
        return Ok(None);
    };
    let game = run.game();
    if game.state.object(spell).zone() != crate::state::Zone::Stack {
        return Ok(None);
    }
    let one = crate::objects::copy::peel_spell_copy(game.state, game.table, game.sink, spell)?;
    Ok(Some(game.state.object_ref(one)))
}

/// What the store keeps of the resolving instruction about `matching`, its words aside,
/// and how long it lasts. `amount` is what it counts ([`DamageEffect::amount`]).
pub(super) fn stored<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    duration: vellum_card::Duration,
    amount: u16,
) -> (DamageEffect<L>, crate::state::Duration) {
    let controller = run.resolution().entry.controller();
    let (card, face, ability) = run.resolution().text();
    let part = ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.damage_change_part(matching))
        .expect("the instruction is in the ability it came from");
    let effect = DamageEffect::new(face, ability, part, amount, controller);
    (effect, continuous::lasting(duration, controller))
}

/// The instruction that deals damage to a permanent instead ([`Rewrite::DealtTo`]): that
/// permanent is the one `to` names now: the source itself, a target, one chosen earlier in the
/// resolution or one enchanted by the source, as it was last if the source has left. With none on the
/// battlefield, nothing starts. When `matching` is about the damage to the source of the ability,
/// the effect keeps that permanent as the object it is, and nothing starts once it has left the
/// battlefield (see CR 400.7). When it is about the damage that one object deals
/// ([`Filter::OneOf`]), "by target attacking creature", the effect keeps that object too, whatever
/// becomes of it afterwards.
fn redirection<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    to: vellum_card::Objects,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let from = if let Filter::OneOf(&dealer) = matching.source {
        let Some(dealer) = one_dealer(run, dealer)? else {
            return Ok(Outcome::NOTHING);
        };
        Some(dealer)
    } else {
        None
    };
    let Some(chosen) = run.scene().objects(to).sole() else {
        return Ok(Outcome::NOTHING);
    };
    if !run.game().state.object(chosen).on_battlefield() {
        return Ok(Outcome::NOTHING);
    }
    let protected = if let Some(Recipients::Permanents(from @ Objects::This)) = matching.to {
        let Some(from) = run.permanents(from).slots().sole() else {
            return Ok(Outcome::NOTHING);
        };
        Some(run.state().object_ref(from))
    } else {
        None
    };
    let (stored, duration) = stored(run, matching, duration, 0);
    let (game, resolution) = run.resolving();
    let mut effect = (stored.with_words(resolution.kept_words(game)?)).with_from(from);
    if let Some(protected) = protected {
        effect = effect.with_protected(protected);
    }
    let chosen = game.state.object_ref(chosen);
    continuous::start(
        game,
        resolution,
        Continuous::DamageTo(Subject::Object(chosen), effect),
        duration,
    )?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// The instruction that changes the next damage of each permanent `by` names now
/// ([`Rewrite::MultiplyNext`]): one effect on each, so that it ends as the permanent leaves.
fn of_next_damage<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    by: Objects,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let (stored, duration) = stored(run, matching, duration, 0);
    if let Some(one) = crate::zones::tokens::stack::that_one(run, by)? {
        let (game, resolution) = run.resolving();
        let of = Subject::Object(game.state().object_ref(one));
        continuous::start(game, resolution, Continuous::DamageTo(of, stored), duration)?;
        return Ok(Outcome::acted_on(run.state(), Bitboard::single(one)));
    }
    let named = run.permanents(by);
    let mut left = named;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let (game, resolution) = run.resolving();
        let of = Continuous::DamageTo(Subject::Object(permanent.into()), stored);
        continuous::start(game, resolution, of, duration)?;
    }
    Ok(Outcome::acted_on(run.state(), named.slots()))
}

/// The instruction that deals the damage to a target to a player instead
/// ([`Rewrite::DealtToPlayer`]). The effect keeps the target as the object it is (see CR 400.7),
/// and nothing starts once it has left the battlefield.
#[cold]
#[inline(never)]
fn to_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    whom: Players,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let Some(Recipients::Permanents(about)) = matching.to else {
        return Ok(Outcome::NOTHING);
    };
    let Some(protected) = one_dealer(run, about)? else {
        return Ok(Outcome::NOTHING);
    };
    let Some(to) = redirect_next::named(run, Recipients::Players(whom)) else {
        return Ok(Outcome::NOTHING);
    };
    let (stored, duration) = stored(run, matching, duration, 0);
    let (game, resolution) = run.resolving();
    let effect = stored
        .with_words(resolution.kept_words(game)?)
        .with_protected(protected);
    continuous::start(game, resolution, Continuous::DamageTo(to, effect), duration)?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// Adds the effects in force that change `p`. Out of line: only a game where such an effect or
/// another damage replacement is in force comes here.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "the definition check refuses every other change of damage"
)]
#[allow(clippy::too_many_lines, reason = "one arm for each change of damage")]
#[cold]
#[inline(never)]
pub(super) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    for at in s.damage_effects() {
        let found = ability_of(t, at.source, at.effect.face, at.effect.ability)
            .and_then(|ability| ability.damage_change_at(at.effect.part()));
        let Some((matching, rewrite)) = found else {
            continue;
        };
        let change = match rewrite {
            Rewrite::Multiply(n) => Change::Multiply(n),
            Rewrite::Plus(n) => Change::Plus(u32::from(n)),
            Rewrite::PlusAmount(_) => Change::Plus(u32::from(at.effect.amount)),
            Rewrite::SetDamage(n) => Change::Exactly(n),
            Rewrite::MultiplyNext { times, .. } => {
                if (at.to == Some(p.source) || at.effect.from() == Some(p.source))
                    && matching.combat.is_none_or(|combat| combat == p.combat)
                {
                    add(Candidate {
                        key: Key::Shield(at.timestamp),
                        change: Change::MultiplyNext(times),
                        at: 0,
                        shown: shown(s, t, at.source)?,
                    })?;
                }
                continue;
            }
            Rewrite::AlsoDealtToController | Rewrite::RemoveCountersInstead(_) => {
                if let Some(candidate) = by_maker::candidate(s, t, &at, rewrite, p)? {
                    add(candidate)?;
                }
                continue;
            }
            Rewrite::RedirectNextToController { .. } => {
                if at.effect.from().is_none_or(|from| from == p.source)
                    && accepts(s, t, &at, (matching, true), p)
                    && let Some(candidate) = redirect_next::next_to_controller(s, t, &at, p)?
                {
                    add(candidate)?;
                }
                continue;
            }
            Rewrite::DealtTo(_) => Change::RedirectToChosen,
            Rewrite::RedirectAllToController => {
                if accepts(s, t, &at, (matching, true), p) {
                    let by = Key::Shield(at.timestamp);
                    let shown = shown(s, t, at.source)?;
                    if let Some(candidate) = to_controller::lasting(s, p, by, shown) {
                        add(candidate)?;
                    }
                }
                continue;
            }
            // Damage to a player who has left the game is not redirected (see CR 614.9).
            Rewrite::DealtToPlayer(_) => {
                if s.players().contains(at.player) && accepts(s, t, &at, (matching, true), p) {
                    add(Candidate {
                        key: Key::RedirectToPlayer(at.timestamp, at.player),
                        change: Change::RedirectToChosen,
                        at: 0,
                        shown: shown(s, t, at.source)?,
                    })?;
                }
                continue;
            }
            Rewrite::RedirectAllFrom { .. } => {
                if let Some(candidate) = redirect_all::candidate(s, t, &at, p)? {
                    add(candidate)?;
                }
                continue;
            }
            Rewrite::RedirectNext { .. } => {
                if at.effect.from().is_none_or(|from| from == p.source)
                    && accepts(s, t, &at, (matching, true), p)
                    && let Some(candidate) = redirect_next::candidate(s, t, &at)?
                {
                    add(candidate)?;
                }
                continue;
            }
            Rewrite::MayBeDealtToYou => {
                if accepts(s, t, &at, (matching, true), p)
                    && let Some(candidate) = may_take::candidate(s, t, &at)?
                {
                    add(candidate)?;
                }
                continue;
            }
            Rewrite::RedirectNextEvent { .. } => {
                if let Some(candidate) = redirect_event::candidate(s, t, &at, matching, p)? {
                    add(candidate)?;
                }
                continue;
            }
            Rewrite::DestroyInsteadOnce => {
                if let Some(candidate) = destroy_next::candidate(s, t, &at, matching, p)? {
                    add(candidate)?;
                }
                continue;
            }
            _ => continue,
        };
        // See CR 614.9. A permanent that left or can't be dealt damage gets none.
        // Damage already going to it needs no redirection.
        let chosen = if change == Change::RedirectToChosen {
            let Some(chosen) = (at.to)
                .filter(|&r| s.is_current(r))
                .and_then(|r| redirected_to(s, r.slot, true))
            else {
                continue;
            };
            if matches!(p.to, Recipient::Permanent(r) if r.slot == chosen) {
                continue;
            }
            Some(chosen)
        } else {
            None
        };
        if accepts(s, t, &at, (matching, at.to.is_some()), p) {
            add(Candidate {
                key: match chosen {
                    Some(slot) => Key::Redirect(at.timestamp, slot),
                    None => Key::Shield(at.timestamp),
                },
                change,
                at: 0,
                shown: shown(s, t, at.source)?.or(chosen),
            })?;
        }
    }
    Ok(())
}

/// Whether the effect applies to `p`: damage of its kind, from a source its filter accepts, to
/// its player or, where it says so, to a permanent that player controls now, or to anything where
/// it names no recipient. With `redirects` the effect deals the damage to something else.
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    (matching, redirects): (&DamageMatch, bool),
    p: &Damage<L>,
) -> bool {
    let words = || s.words_by(None, at.effect.words);
    let to = match p.to {
        // "The next 1 damage that would be dealt to this creature", or "all damage that would be
        // dealt to it": to the object it was.
        to if let Some(protected) = at.effect.protected() => {
            to == Recipient::Permanent(protected) && s.is_current(protected)
        }
        // "The next 1 damage that would be dealt to target creature, planeswalker, or player".
        to if let Some(player) = at.effect.covered_player() => to == Recipient::Player(player),
        // A redirection: "all damage that would be dealt to creatures you control", or "to you
        // and permanents you control": whichever are of that kind, under the control of the
        // effect's controller, as they would be dealt it.
        to if redirects && matching.to.is_some() => match (to, matching.to) {
            (
                Recipient::Player(player),
                Some(Recipients::Players(Players::You) | Recipients::Both(Players::You, _)),
            ) => player == at.effect.controller,
            (
                Recipient::Permanent(r),
                Some(
                    Recipients::Permanents(Objects::All { filter, .. })
                    | Recipients::Both(Players::You, Objects::All { filter, .. }),
                ),
            ) => s.is_current(r) && filter.matches(s, t, r.slot, at.effect.controller, &words()),
            _ => false,
        },
        _ if matching.to.is_none() => true,
        to if let Some(kind) = matching.players_and_kind() => match to {
            Recipient::Player(_) => true,
            Recipient::Permanent(r) => {
                s.is_current(r) && kind.matches(s, t, r.slot, at.effect.controller, &words())
            }
        },
        // "If a creature would deal combat damage to a creature": to the permanents of a kind alone.
        to if let Some(Recipients::Permanents(Objects::All { filter, .. })) = matching.to => {
            matches!(to, Recipient::Permanent(r) if s.is_current(r)
                && filter.matches(s, t, r.slot, at.effect.controller, &words()))
        }
        Recipient::Player(player) => player == at.player,
        Recipient::Permanent(r) => {
            matches!(matching.to, Some(Recipients::Both(..)))
                && s.is_current(r)
                && s.controller(r.slot) == at.player
        }
    };
    to && matching.combat.is_none_or(|combat| combat == p.combat)
        && (matching.source == Filter::Any
            || matches!(matching.source, Filter::OneOf(_)) && at.effect.from() == Some(p.source)
            || accepts_source(
                s,
                t,
                matching.source,
                p.source,
                at.effect.controller,
                &words(),
            ))
}
