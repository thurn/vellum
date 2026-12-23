//! What a permanent's own ability does as it transforms ([`Replaced::ThisTransforms`]): "As this
//! creature transforms into [name], [do something]."
//!
//! Implements: CR 701.27i

use vellum_card::{Ability, ChosenKind, ObjectAbility, Replaced, Rewrite};
use vellum_kernel::reference::Permanent;

use crate::card::{Flow, Stop};
use crate::ids::Seat;
use crate::interpret::{self, Run};
use crate::layout::Layout;
use crate::replacement;
use crate::resolution::Resolution;
use crate::state::{AbilityRef, PendingTrigger, TriggerInfo, TriggeredAbility};

/// Has the permanent in `slot`, which has just turned over, do what its abilities say it does as
/// it transforms: "If a double-faced permanent would have an 'As [this permanent] transforms . .
/// .' ability after it transforms or converts, that ability is applied while that permanent is
/// transforming or converting, not afterward." ([CR 701.27i]) The abilities are those of the face
/// now up, so one that names the face it transforms into applies only on that transform. The
/// permanent's controller makes the choice and is "you", whoever had it transform.
///
/// Out of line: only a game with a card that says so comes here
/// ([`crate::table::Capability::ActsAsTransforms`]).
///
/// [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
#[cold]
#[inline(never)]
pub(super) fn apply<L: Layout>(run: &mut Run<'_, '_, L>, slot: L::Slot) -> Result<(), Stop> {
    let game = run.game();
    let Some(permanent) = game.state.permanent_at(slot) else {
        return Ok(());
    };
    let abilities: Vec<(ObjectAbility, &'static Ability, Rewrite)> =
        replacement::statics(game.state, game.table, slot, |_, r| {
            matches!(r.replaces, Replaced::ThisTransforms).then_some(r.rewrite)
        })
        .collect();
    for (index, ability, rewrite) in abilities {
        crate::coverage::hit(ability);
        let controller = run.state().controller(slot);
        if let Rewrite::Choose(kind, _) = rewrite {
            choose(run, slot, controller, kind)?;
        } else {
            carry_out(run, permanent, controller, (index, ability))?;
        }
    }
    Ok(())
}

/// The permanent's controller chooses a player of `kind`, whom the permanent remembers in place of
/// one it chose before. With one player to choose, nobody is asked. The question goes through the
/// run's record of answers, as one a permanent asks as it enters does, since the instruction to
/// transform asks nothing itself.
fn choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    slot: L::Slot,
    controller: Seat,
    kind: ChosenKind,
) -> Result<(), Stop> {
    let game = run.game();
    if let Some(value) = replacement::choose_player(game.state, game.sink, slot, controller, kind)?
    {
        game.state.choose_anew(slot, value)?;
    }
    Ok(())
}

/// Carries out the body of `ability`, which asks nothing (the card table refuses one that does), as
/// a resolution carries out instructions, with the permanent as its source and `controller` as
/// "you".
fn carry_out<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanent: Permanent<L>,
    controller: Seat,
    (index, ability): (ObjectAbility, &'static Ability),
) -> Flow {
    let game = run.game();
    let (card, face, index) =
        replacement::ability_card(game.state, game.table, permanent.slot(), index);
    let source = permanent.into();
    let of = PendingTrigger {
        of: AbilityRef {
            source: Some(source),
            card,
            face,
            ability: TriggeredAbility::own(index),
            controller: controller.into(),
        },
        info: TriggerInfo::default(),
        words: None,
        batch: Default::default(),
    };
    let mut resolution = Resolution::of_trigger(&of, ability);
    game.sink.enter_source(|| source);
    let flow = interpret::resolve_own(game, &mut resolution);
    game.sink.leave();
    flow
}
