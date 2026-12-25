//! Protection from colors that a resolving effect settles as it begins.
//!
//! Implements: none. The parts of protection are in `crate::replacement::protection`.

use vellum_card::{ChosenKind, Colors, Protection};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::protection::Protections;
use vellum_kernel::reference::Permanents;

use crate::card::Stop;
use crate::interpret::{Run, choices};
use crate::layout::Layout;

/// The colors that `from` names for `permanents` as the effect begins, which it then gives
/// protection from for as long as it lasts: "the color of your choice", which the controller of
/// what is resolving chooses (see CR 608.2d), colorless where that is offered too, or the colors of objects (see [CR 608.2h]): "If an
/// effect requires information from the game (such as the number of creatures on the
/// battlefield), the answer is determined only once, when the effect is applied."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn colors<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Protection,
    permanents: Permanents<L>,
) -> Result<Protections, Stop> {
    if let Protection::ColorsOf(&objects) = from {
        return Ok(Protections::from_colors(run.scene().colors_of(objects)));
    }
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let kind = if from == Protection::ColorlessOrChosenColor {
        ChosenKind::ColorOrColorless
    } else {
        ChosenKind::Color
    };
    let ChosenValue::Color(color) =
        choices::catalog(game, resolution, you, kind, permanents.slots())?
    else {
        unreachable!("a color is chosen as a color")
    };
    Ok(if color == Colors::NONE {
        Protections::COLORLESS
    } else {
        Protections::from_colors(color)
    })
}

impl<L: Layout> crate::interpret::Scene<'_, L> {
    /// The colors that one of `objects` has, or had as it was moved.
    pub(crate) fn colors_of(&self, objects: vellum_card::Objects) -> Colors {
        let here = self.objects(objects).fold(Colors::NONE, |colors, slot| {
            colors.union(self.s.colors(self.t, slot))
        });
        self.moved(objects)
            .fold(here, |colors, known| colors.union(known.colors))
    }
}
