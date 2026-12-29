//! Protection from colors that a resolving effect settles as it begins.
//!
//! Implements: none. The parts of protection are in `crate::replacement::protection`.

use vellum_card::{ChosenKind, Colors, Filter, Protection, Types};
use vellum_kernel::chosen::{CARD_TYPES, ChosenValue};
use vellum_kernel::protection::Protections;
use vellum_kernel::reference::Permanents;

use crate::bitboard::Bitboard;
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
            | Protection::ArtifactOrChosenColor
            | Protection::ColorsOf(_)
            | Protection::SourceChosenColor
            | Protection::OutsideCommanderIdentity
            | Protection::From(Filter::Chosen(ChosenKind::CardType))
    )
}

/// The colors or card type that `from` names for `permanents` as the effect begins, which it
/// then gives protection from for as long as it lasts: "the color of your choice", colorless
/// or artifacts where either is offered too, or "the card type of your choice", which the controller of what is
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
    if from == Protection::SourceChosenColor {
        return Ok(Protections::from_colors(run.scene().source_chosen_color()));
    }
    let chosen = run.chosen_value();
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    if from == Protection::OutsideCommanderIdentity {
        return Ok(Protections::from_colors(
            game.state
                .colors_outside_commander_identity(game.table, you),
        ));
    }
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
    // "You and each permanent you control gain protection from the color of your choice": one
    // color, which the change to the player chose just before.
    if from == Protection::ChosenColor
        && let Some(ChosenValue::Color(color)) = chosen
    {
        return Ok(Protections::from_colors(color));
    }
    let kind = if from == Protection::ColorlessOrChosenColor {
        ChosenKind::ColorOrColorless
    } else if from == Protection::ArtifactOrChosenColor {
        ChosenKind::ArtifactOrColor
    } else {
        ChosenKind::Color
    };
    let chosen = choices::catalog(game, resolution, you, kind, permanents.slots())?;
    if matches!(chosen, ChosenValue::Artifacts) {
        return Ok(Protections::from_types(Types::ARTIFACT));
    }
    let ChosenValue::Color(color) = chosen else {
        unreachable!("a color or artifacts is chosen")
    };
    Ok(if color == Colors::NONE {
        Protections::COLORLESS
    } else {
        Protections::from_colors(color)
    })
}

/// Has the controller of what is resolving choose the color that a player gains protection from,
/// unless this resolution chose one (see CR 608.2d), and keeps it for the change to the player and
/// for the instructions after it.
#[cold]
#[inline(never)]
pub(super) fn choose_for_players<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<(), Stop> {
    if matches!(run.chosen_value(), Some(ChosenValue::Color(_))) {
        return Ok(());
    }
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let color = choices::catalog(game, resolution, you, ChosenKind::Color, Bitboard::EMPTY)?;
    run.remember_chosen(color);
    Ok(())
}

/// The colors that `from` names for a player as a resolving effect gives them protection
/// ([`vellum_card::Governed::PlayerProtection`]): the one chosen by [`choose_for_players`], or
/// those its words name. The card table refuses an effect that gives any other quality.
#[cold]
#[inline(never)]
pub(super) fn of_players<L: Layout>(run: &mut Run<'_, '_, L>, from: Protection) -> Colors {
    if let Protection::ColorWords(colors) = from {
        let (game, resolution) = run.resolving();
        return colors.read(&resolution.words(game));
    }
    if let Some(ChosenValue::Color(color)) = run.chosen_value() {
        color
    } else {
        Colors::NONE
    }
}

impl<L: Layout> crate::interpret::Scene<'_, L> {
    /// The color the source chose as it entered, or none, read even once it has left
    /// (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last
    /// known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub(crate) fn source_chosen_color(&self) -> Colors {
        let chosen =
            (self.subject.of.source).and_then(|source| self.s.chosen_by(source, ChosenKind::Color));
        if let Some(ChosenValue::Color(color)) = chosen {
            color
        } else {
            Colors::NONE
        }
    }

    /// The colors that one of `objects` has, or had as it was moved.
    pub(crate) fn colors_of(&self, objects: vellum_card::Objects) -> Colors {
        let here = self.objects(objects).fold(Colors::NONE, |colors, slot| {
            colors.union(self.s.colors(self.t, slot))
        });
        self.moved(objects)
            .fold(here, |colors, known| colors.union(known.colors))
    }
}
