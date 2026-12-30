//! A color, creature type or basic land type that a resolving effect gives permanents, chosen
//! by its controller ([`Modification::Chosen`]).
//!
//! Implements: none. Settles the value that a modification of a resolving effect names.

use vellum_card::{ChosenKind, Modification, Objects, RuleChange};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::effects::Resolved;
use vellum_kernel::reference::Permanent;

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, Stop};
use crate::fixed::Full;
use crate::interpret::{Run, choices, no_primitive};
use crate::layout::Layout;
use crate::state::{Continuous, Duration, LayerChange, Subject};

/// The change `modification`, a [`Modification::Chosen`] of `kind` or a
/// [`Modification::HexproofFromChosenColor`] of a color, makes to the objects `affected`: with
/// the value of that kind this resolution chose before it, as "each land you control becomes
/// that type" reads it, else with one the controller chooses now, as "becomes the color of your
/// choice" asks (see [CR 608.2d]): "If an effect of a spell or ability offers any choices other
/// than choices already made as part of casting the spell, activating the ability, or otherwise
/// putting the spell or ability on the stack, the player announces these while applying the
/// effect." The change holds the value, so nothing chosen later alters it. `None` when it
/// changes nothing: an effect on no object, which asks nothing.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn settled<L: Layout>(
    run: &mut Run<'_, '_, L>,
    modification: Modification,
    kind: ChosenKind,
    affected: Bitboard<L::Slot>,
) -> Result<Option<LayerChange<L>>, Stop> {
    if affected.is_empty() {
        return Ok(None);
    }
    let earlier = run.chosen_value().filter(|value| value.kind() == kind);
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let value = match earlier {
        Some(value) => value,
        None => choices::catalog(game, resolution, you, kind, affected)?,
    };
    let words = resolution.words(game);
    match LayerChange::resolve(modification, game.table, you, &words, &|_| Some(value))? {
        Resolved::Apply(change) => Ok(Some(change)),
        Resolved::Skip => Ok(None),
        Resolved::ReadInLayers => no_primitive(&modification),
    }
}

/// The color an effect of `modifications` gives, chosen once for the spells and permanents
/// among `objects` together ("target spell or permanent becomes the color of your choice").
/// `None` where it gives no chosen color, or where no spell is among them, which leaves the
/// choice to the permanents' own effect ([`settled`]).
#[cold]
#[inline(never)]
pub(super) fn color_with_spells<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    modifications: &[Modification],
) -> Result<Option<LayerChange<L>>, Stop> {
    let Some(&modification) = modifications.iter().find(|m| is_chosen_color(m)) else {
        return Ok(None);
    };
    let selected = run.scene().objects(objects);
    let state = run.state();
    let spells = selected.filter(|slot| state.spell(state.object_ref(slot)).is_some());
    if spells.is_empty() {
        return Ok(None);
    }
    settled(run, modification, ChosenKind::Color, selected)
}

/// Whether `modification` gives a color that is chosen as the effect begins.
pub(super) fn is_chosen_color(modification: &Modification) -> bool {
    matches!(
        modification,
        Modification::Chosen {
            kind: ChosenKind::Color,
            ..
        }
    )
}

/// The change [`Modification::ColorOfManaProduced`] makes: the color of the mana that the resolving
/// mana ability added replaces the others (see [CR 105.3]): "If an effect gives an object a new
/// color, the new color replaces all previous colors the object had". `None` for colorless mana,
/// which has no color to give.
///
/// [CR 105.3]: https://yawgatog.com/resources/magic-rules/#R1053
#[cold]
#[inline(never)]
pub(super) fn color_of_mana<L: Layout>(run: &Run<'_, '_, L>) -> Option<LayerChange<L>> {
    let mana = run.resolution().mana;
    (mana != ManaColor::Colorless)
        .then(|| LayerChange::SetColors(vellum_card::Colors(1 << mana.index())))
}

/// Starts "it can't be blocked by creatures of that color this turn" or "by creatures that player
/// controls" on `permanent`, of the color or the player this resolution chose before it. The entry
/// keeps the color, or the player's seat, as its number ([`Continuous::RuleBy`]), so nothing chosen
/// later alters it, and one creature may have two of them with different choices. With nothing
/// chosen it changes nothing.
#[cold]
#[inline(never)]
pub(super) fn unblockable_by_choice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    permanent: Permanent<L>,
    duration: Duration,
) -> Result<(), Full> {
    let by = match run.chosen_value() {
        Some(ChosenValue::Color(color)) => u32::from(color.0),
        Some(ChosenValue::Player(player)) => u32::from(player.get()),
        _ => return Ok(()),
    };
    let (game, resolution) = run.resolving();
    let id = (game.table.rule_id(rule)).expect("a rule change its ability names");
    let subject = Subject::Object(permanent.into());
    let change = Continuous::RuleBy(subject, id, by);
    super::start(game, resolution, change, duration)
}
