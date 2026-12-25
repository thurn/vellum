//! Protection from colors that a resolving effect settles as it begins.
//!
//! Implements: none. The parts of protection are in `crate::replacement::protection`.

use vellum_card::{ChosenKind, Colors, Filter, Protection};
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::protection::Protections;
use vellum_kernel::reference::Permanents;

use crate::card::Stop;
use crate::interpret::{Run, choices};
use crate::layout::Layout;

/// Whether a resolving effect settles `from` before applying it rather than resolving it as a
/// static protection quality.
#[inline]
pub(super) const fn is_settled(from: Protection) -> bool {
    matches!(
        from,
        Protection::ChosenColor
            | Protection::ColorlessOrChosenColor
            | Protection::ColorsOf(_)
            | Protection::From(Filter::Chosen(ChosenKind::CardType))
    )
}

/// The colors or card type that `from` names for `permanents` as the effect begins, which it
/// then gives protection from for as long as it lasts: "the color of your choice", colorless
/// where that is offered too, or "the card type of your choice", which the controller of what is
/// resolving chooses (see CR 608.2d), or the colors of objects (see [CR 608.2h]): "If an effect
/// requires information from the game (such as the number of creatures on the battlefield), the
/// answer is determined only once, when the effect is applied."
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
    if matches!(from, Protection::From(Filter::Chosen(ChosenKind::CardType))) {
        let ChosenValue::CardType(n) = choices::catalog(
            game,
            resolution,
            you,
            ChosenKind::CardType,
            permanents.slots(),
        )?
        else {
            unreachable!("a card type is chosen as a card type")
        };
        return Ok(Protections::from_types(CARD_TYPES[usize::from(n)].0));
    }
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
