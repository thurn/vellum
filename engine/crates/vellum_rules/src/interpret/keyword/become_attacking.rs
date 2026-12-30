//! A creature on the battlefield that an effect says is attacking
//! ([`vellum_card::KeywordEffect::BecomeAttacking`]).
//!
//! Implements: none. States an attack as CR 508.4 says, which `zones::arrival` declares.

use vellum_card::{Objects, Part, Players, Prompt, Purpose, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::combat;
use crate::continuous::layers;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::state::AttackTarget;

/// [`vellum_card::KeywordEffect::BecomeAttacking`]: the controller of the spell or ability chooses
/// a player or planeswalker that a creature of `with` is attacking now, and each of `objects` is
/// attacking it. The effect says who chooses, where otherwise the creature's controller would
/// (see [CR 508.4]): "if an effect states that a creature is attacking, its controller chooses
/// which defending player, planeswalker a defending player controls, or battle a defending player
/// protects it's attacking (unless the effect has already specified)."
///
/// It was not declared as an attacker, so it doesn't tap and nothing triggers on it attacking (see
/// [CR 508.4]): "Such creatures are "attacking" but, for the purposes of trigger events and
/// effects, they never "attacked."" What bars it from being declared as an attacker does not matter
/// for the same reason.
///
/// A battle that a creature attacks is not offered, and one choice is not asked. Where nothing is
/// attacked any more, or the creature is not the attacking player's (see [CR 506.3b]), it does not
/// become an attacking creature. The outcome is the creatures that did.
///
/// [CR 506.3b]: https://yawgatog.com/resources/magic-rules/#R5063b
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    with: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(with) = run.one(with) else {
        return Ok(Outcome::NOTHING);
    };
    let mut named = run.permanents(objects);
    let mut joining = Bitboard::EMPTY;
    let game = run.game();
    // Who controls the creature may have changed earlier in the same resolution.
    layers::refresh(game.state, game.table, game.sink)?;
    let s = &*game.state;
    if !combat::in_combat(s.turn().step()) || s.turn().active() != with {
        return Ok(Outcome::NOTHING);
    }
    while let Some(permanent) = s.next_permanent(&mut named) {
        let slot = permanent.slot();
        let types = s.derived(slot).types;
        if s.controller(slot) == with
            && types.contains(Types::CREATURE)
            && !types.contains(Types::BATTLE)
            && !s.object(slot).is_attacking()
        {
            joining.insert(slot);
        }
    }
    let mut targets = combat::attack_targets(s)?;
    targets.retain(|&opt| {
        let Some(target @ (AttackTarget::Player(_) | AttackTarget::Planeswalker(_))) =
            combat::target_of(s, opt)
        else {
            return false;
        };
        s.battlefield()
            .iter()
            .any(|&slot| s.object(slot).attack_target() == Some(target))
    });
    if joining.is_empty() || targets.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let chooser = resolution.controller();
    let prompt = Prompt::new(Purpose::Attack).part(Part::Aim);
    let chosen = choices::aim(
        game,
        resolution,
        chooser,
        joining,
        targets.as_slice(),
        prompt,
    )?;
    let s = &mut *game.state;
    if let Some(target) = combat::target_of(s, chosen) {
        let mut left = s.permanents_in(joining);
        while let Some(permanent) = s.next_permanent(&mut left) {
            // Its target is the one chosen, whatever player this names first.
            s.declare_attacker(permanent, chooser);
            s.choose_attacked(permanent, target);
        }
    }
    // A static ability may ask which creatures are attacking, or are unblocked.
    game.state.unblocked_changed();
    layers::refresh(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(run.state(), joining))
}
