//! "Double" and "triple" a permanent's power, toughness or both ([`Modification::MultiplyPt`]).
//!
//! Implements: CR 701.10b, CR 701.10c

use vellum_card::Modification;
use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanents;

use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{Continuous, Duration, LayerChange};

/// Starts the effect of each [`Modification::MultiplyPt`] among `modifications` on each of
/// `permanents` ([CR 701.10b]): "To double a creature’s power, that creature gets +X/+0, where X is
/// that creature’s power as the spell or ability that doubles its power resolves." The change of a number below 0 is below 0
/// too, which is what [CR 701.10c] asks for: "the creature gets -X/-0, where X is the
/// difference between 0 and its power." Tripling adds twice the number.
///
/// The permanents begin one after another. No static ability's amount reads a power or
/// toughness of another permanent, so an earlier change never alters a later one. [`Full`] for a
/// change past the power and toughness `L` holds.
///
/// [CR 701.10b]: https://yawgatog.com/resources/magic-rules/#R70110b
/// [CR 701.10c]: https://yawgatog.com/resources/magic-rules/#R70110c
#[cold]
#[inline(never)]
pub(super) fn start<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
    modifications: &[Modification],
    duration: Duration,
) -> Result<(), Full> {
    for &modification in modifications {
        let Modification::MultiplyPt {
            factor,
            power,
            toughness,
        } = modification
        else {
            continue;
        };
        let more = |multiplies: bool, now: L::Pt| {
            if !multiplies {
                return Ok(L::Pt::ZERO);
            }
            (now.to_i64().checked_mul(i64::from(factor) - 1))
                .and_then(L::Pt::try_from_i64)
                .ok_or(Full::here())
        };
        let mut left = permanents;
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let (game, resolution) = run.resolving();
            let slot = permanent.slot();
            let change = LayerChange::ModifyPt(
                more(power, game.state.power(game.table, slot))?,
                more(toughness, game.state.toughness(game.table, slot))?,
            );
            super::start(
                game,
                resolution,
                Continuous::Layer(permanent, change),
                duration,
            )?;
        }
    }
    Ok(())
}
