//! Damage replacements that a resolved spell or ability started, for as long as it said: "until
//! your next turn, if a source would deal damage to that player or a permanent that player
//! controls, it deals double that damage instead."
//!
//! Implements: none. The damage module applies them with the other replacements of damage.

use vellum_card::{DamageMatch, Filter, Players, Recipients, Rewrite, Words};

use vellum_kernel::filter::Evaluate as _;

use super::{Candidate, Change, Damage, Key, ability_of, accepts_source, shown};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, UnsignedNumber as _};
use crate::replacement::event::Recipient;
use crate::state::{Continuous, DamageEffect, DamageEffectAt, State};
use crate::table::GameTable;
use crate::{bitboard::Bitboard, continuous};

/// [`Effect::ReplaceDamage`](vellum_card::Effect::ReplaceDamage): starts the effect on each player
/// the instruction names now. The permanents those players control are not fixed: whoever
/// controls a permanent as it would be dealt damage is asked then, since the effect changes
/// neither the characteristics nor the control of any object (see [CR 611.2c]). An effect on
/// damage to any permanent or player, or to any player or a permanent of a kind, is kept once, on the player who controls the spell or
/// ability. An amount it adds is read now, and adding 0 starts nothing.
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    rewrite: Rewrite,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let players = match matching.to {
        _ if matching.players_and_kind().is_some() => Players::You,
        Some(Recipients::Players(players) | Recipients::Both(players, _)) => players,
        None => Players::You,
        Some(
            Recipients::Permanents(_) | Recipients::PlayersWho(..) | Recipients::AttackedByThis,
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
    let entry = &run.resolution().entry;
    let (controller, card) = (entry.controller(), entry.card());
    let (face, ability) = (entry.face(), entry.ability());
    let duration = continuous::lasting(duration, controller);
    let part = ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.damage_change_part(matching))
        .expect("the instruction is in the ability it came from");
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let effect = DamageEffect {
            face,
            ability,
            part,
            plus,
            controller,
            colors: resolution.words(game).color_changes(),
        };
        continuous::start(
            game,
            resolution,
            Continuous::Damage(player, effect),
            duration,
        )?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// Adds the effects in force that change `p`. Out of line: only a game where such an effect or
/// another damage replacement is in force comes here.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "the definition check refuses every other change of damage"
)]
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
            .and_then(|ability| ability.damage_change_at(at.effect.part));
        let Some((matching, rewrite)) = found else {
            continue;
        };
        let change = match rewrite {
            Rewrite::Multiply(n) => Change::Multiply(n),
            Rewrite::Plus(n) => Change::Plus(u32::from(n)),
            Rewrite::PlusAmount(_) => Change::Plus(u32::from(at.effect.plus)),
            _ => continue,
        };
        if accepts(s, t, &at, matching, p) {
            add(Candidate {
                key: Key::Shield(at.timestamp),
                change,
                at: 0,
                shown: shown(s, t, at.source)?,
            })?;
        }
    }
    Ok(())
}

/// Whether the effect applies to `p`: damage of its kind, from a source its filter accepts, to
/// its player or, where it says so, to a permanent that player controls now, or to anything where
/// it names no recipient.
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    matching: &DamageMatch,
    p: &Damage<L>,
) -> bool {
    let words = || Words::of_color_changes(at.effect.colors);
    let to = match p.to {
        _ if matching.to.is_none() => true,
        to if let Some(kind) = matching.players_and_kind() => match to {
            Recipient::Player(_) => true,
            Recipient::Permanent(r) => {
                s.is_current(r) && kind.matches(s, t, r.slot, at.effect.controller, &words())
            }
        },
        Recipient::Player(player) => player == at.player,
        Recipient::Permanent(r) => {
            matches!(matching.to, Some(Recipients::Both(..)))
                && s.is_current(r)
                && s.controller(r.slot) == at.player
        }
    };
    to && matching.combat.is_none_or(|combat| combat == p.combat)
        && (matching.source == Filter::Any
            || accepts_source(
                s,
                t,
                matching.source,
                p.source,
                at.effect.controller,
                &words(),
            ))
}
