//! Damage replacements that a resolved spell or ability started, for as long as it said: "until
//! your next turn, if a source would deal damage to that player or a permanent that player
//! controls, it deals double that damage instead."
//!
//! Implements: none. The damage module applies them with the other replacements of damage.

use vellum_card::{DamageMatch, Filter, Recipients, Rewrite, Words};

use super::{Candidate, Change, Damage, Key, body_of, shown};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::{Continuous, DamageEffect, DamageEffectAt, State};
use crate::table::GameTable;
use crate::{bitboard::Bitboard, continuous};

/// [`Effect::ReplaceDamage`](vellum_card::Effect::ReplaceDamage): starts the effect on each player
/// the instruction names now. The permanents those players control are not fixed: whoever
/// controls a permanent as it would be dealt damage is asked then, since the effect changes
/// neither the characteristics nor the control of any object (see [CR 611.2c]).
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let Some(Recipients::Players(players) | Recipients::Both(players, _)) = matching.to else {
        return Ok(Outcome::NOTHING);
    };
    let entry = &run.resolution().entry;
    let (controller, card) = (entry.controller(), entry.card());
    let (face, ability) = (entry.face(), entry.ability());
    let duration = continuous::lasting(duration, controller);
    let part = body_of(run.game().table, card, face, ability)
        .and_then(|body| body.damage_change_part(matching))
        .expect("the instruction is in the body of the ability it came from");
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let effect = DamageEffect {
            face,
            ability,
            part,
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
        let found = body_of(t, at.source, at.effect.face, at.effect.ability)
            .and_then(|body| body.damage_change_at(at.effect.part));
        let Some((matching, rewrite)) = found else {
            continue;
        };
        let change = match rewrite {
            Rewrite::Multiply(n) => Change::Multiply(n),
            Rewrite::Plus(n) => Change::Plus(u32::from(n)),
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
/// its player or, where it says so, to a permanent that player controls now.
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    matching: &DamageMatch,
    p: &Damage<L>,
) -> bool {
    let to = match p.to {
        Recipient::Player(player) => player == at.player,
        Recipient::Permanent(r) => {
            matches!(matching.to, Some(Recipients::Both(..)))
                && s.is_current(r)
                && s.controller(r.slot) == at.player
        }
    };
    to && matching.combat.is_none_or(|combat| combat == p.combat)
        && (matching.source == Filter::Any || {
            let words = Words::of_color_changes(at.effect.colors);
            (matching.source).matches(s, t, p.source.slot, at.effect.controller, &words)
        })
}
