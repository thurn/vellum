//! Regenerate ([CR 701.19]).
//!
//! A resolving "regenerate" creates a regeneration shield: an entry of the Effects store on
//! the permanent, lasting until end of turn. The shield is a replacement effect of
//! destruction (see [CR 614.8]): "Regeneration is a destruction-replacement effect." Each
//! destruction is proposed to [`crate::replacement::destruction`], which applies the shields: a
//! destruction by an effect ([`super::destroy`]) and the state-based destruction of a
//! creature with lethal damage (`sba`). A sacrifice and a creature with toughness 0 are not
//! destroyed, so no shield applies to them.
//!
//! [CR 701.19]: https://yawgatog.com/resources/magic-rules/#R70119
//! [CR 614.8]: https://yawgatog.com/resources/magic-rules/#R6148
//!
//! Implements: CR 701.19

use vellum_card::{Objects, RegenerateThen};
use vellum_kernel::effects::RegenerationRider;

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration};

/// [`Effect::Regenerate`](vellum_card::Effect::Regenerate): "Regenerate [permanents]": a
/// shield on each of them ([CR 701.19a]): "If the effect of a resolving spell or ability
/// regenerates a permanent, it creates a replacement effect that protects the permanent the
/// next time it would be destroyed this turn." The outcome is the permanents shielded.
///
/// [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    shield(run, objects, None)
}

/// [`Effect::RegenerateThen`](vellum_card::Effect::RegenerateThen): [`instruction`], where each
/// shield keeps the ability that follows as it is used, and the one player that ability names. The
/// player is settled now. Where they are an illegal target, nothing can follow for them (see
/// CR 608.2b), so the shield only regenerates.
pub(crate) fn then_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    RegenerateThen {
        objects,
        then,
        player,
    }: RegenerateThen,
) -> Result<Outcome<L>, Full> {
    let that_player = player.and_then(|player| run.one(player));
    let rider = (player.is_none() || that_player.is_some()).then(|| RegenerationRider {
        of: crate::stack::delayed_triggers::source(run.resolution(), then),
        player: that_player,
    });
    shield(run, objects, rider)
}

/// A regeneration shield with `rider` on each of `objects`.
fn shield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    rider: Option<RegenerationRider<L>>,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    let mut left = permanents;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let (game, resolution) = run.resolving();
        let shield = Continuous::Regeneration(permanent, rider);
        crate::continuous::start(game, resolution, shield, Duration::EndOfTurn)?;
    }
    Ok(Outcome::acted_on(run.state(), permanents.slots()))
}

/// [`Effect::RemoveAllDamage`](vellum_card::Effect::RemoveAllDamage): "all damage already dealt to
/// [permanents] is healed". It removes the damage marked on them as regeneration does (see
/// CR 701.19a), and does nothing else: they stay untapped and in combat. A creature dealt damage by
/// a source with deathtouch is no longer destroyed for it. The outcome is those permanents.
pub(crate) fn remove_all_damage<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Outcome<L> {
    let permanents = run.permanents(objects);
    let mut left = permanents;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        run.game().state.remove_damage(permanent);
    }
    Outcome::acted_on(run.state(), permanents.slots())
}
