//! Starts rule changes created by a resolving spell or ability.
//!
//! Implements: none. Applies rule changes for the duration their instructions specify
//! (see CR 611.2a).

use vellum_card::{Governed, Objects, Players, RuleChange};

use crate::bitboard::Bitboard;
use crate::filter;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration};

use super::{
    bound, change_rule_about, change_rule_by, chosen, combat_rules, lasting, spell_cost, start,
};

/// [`Effect::ChangeRule`](vellum_card::Effect::ChangeRule): "[Rule change] [duration]"
/// (see CR 613.11): [`change_rule`], for as long as the card says. The outcome is that it did.
pub(crate) fn change_rule_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Full> {
    let duration = lasting(duration, run.resolution().entry.controller());
    if let Governed::CantPhaseIn(objects) = rule.what {
        return crate::objects::phasing::cant_phase_in(run, rule, objects, duration);
    }
    // See CR 611.2b at `bound_source`: a duration that never begins changes no rule.
    if duration.bound_to_source() && !bound::bound_source_begins(run, duration) {
        return Ok(Outcome::NOTHING);
    }
    if let Governed::BlocksIfAble {
        blockers,
        attackers,
    } = rule.what
    {
        return blocks_if_able(run, rule, blockers, attackers, duration);
    }
    let about = run.game().table.rule_id(rule).and_then(|id| {
        // A rule of a set of permanents is kept for the player who made it, and its filter is
        // read as the rule is applied (see CR 611.2c).
        let on_a_permanent =
            !run.game().table.player_rules().contains(id) && rule.what.started_group().is_none();
        on_a_permanent.then(|| rule.what.about()).flatten()
    });
    if let Some(objects) = about {
        let mut permanents = run.permanents(objects);
        let mut about = Bitboard::EMPTY;
        while let Some(permanent) = run.state().next_permanent(&mut permanents) {
            // See CR 611.2b: "If the 'for as long as' duration never starts, the effect does
            // nothing."
            if duration == Duration::WhileTapped
                && !run.state().object(permanent.slot()).is_tapped()
            {
                continue;
            }
            about.insert(permanent.slot());
            if let Governed::BlockedBy { by, .. } = rule.what
                && by.names_a_chosen_color()
            {
                chosen::unblockable_by_chosen_color(run, rule, permanent, duration)?;
                continue;
            }
            if matches!(rule.what, Governed::AttacksPlayerIfAble(_))
                && rule.players == Players::ThatPlayer
            {
                combat_rules::must_attack_that_player(run, rule, permanent, duration)?;
                continue;
            }
            let (game, resolution) = run.resolving();
            change_rule_about(game, resolution, rule, permanent, duration)?;
        }
        return Ok(Outcome::acted_on(run.state(), about));
    }
    // The players read for the controller are found without a scene, which only a rule
    // change on a target or "that player" needs.
    let players = if matches!(rule.players, Players::Target(_) | Players::ThatPlayer) {
        run.scene().players(rule.players)
    } else {
        let you = run.resolution().entry.controller();
        (run.state().players()).filter(|player| filter::is_for(&rule.players, player, you))
    };
    let by = spell_cost::started::amount(run, rule)?;
    let (game, resolution) = run.resolving();
    change_rule_by(game, resolution, rule, by, players, duration)?;
    Outcome::of(Bitboard::EMPTY, 1)
}

/// [`Governed::BlocksIfAble`]: "[blockers] block [attackers] this combat if able", a
/// requirement of each blocker about each attacker (see [CR 509.1c]): "The defending player
/// checks each creature they control to see whether it's affected by any requirements
/// (effects that say a creature must block, or that it must block if some condition is
/// met)." Both sides are read now, as the effect begins (see [CR 611.2c]): "the set of
/// objects it affects is determined when that continuous effect begins." Each pair is an
/// Effects entry on the blocker that names the attacker, and ends when either leaves the
/// battlefield. The outcome is the blockers it is on.
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[cold]
#[inline(never)]
fn blocks_if_able<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    blockers: Objects,
    attackers: Objects,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let mut named = run.permanents(attackers);
    let mut attacking = Vec::new();
    while let Some(attacker) = run.state().next_permanent(&mut named) {
        attacking.push(attacker);
    }
    let mut permanents = run.permanents(blockers);
    let mut about = Bitboard::EMPTY;
    while let Some(blocker) = run.state().next_permanent(&mut permanents) {
        for &attacker in &attacking {
            about.insert(blocker.slot());
            let (game, resolution) = run.resolving();
            let change = Continuous::RuleWith(blocker.into(), id, attacker.into());
            start(game, resolution, change, duration)?;
        }
    }
    Ok(Outcome::acted_on(run.state(), about))
}
