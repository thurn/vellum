//! The kinds of mana that a mana ability makes now, where its product names them by the state of the
//! game ([`Kinds`]).
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.7.

use vellum_card::{Ability, Filter, Kinds, Words};

use super::{colors_could_produce, could_produce, matching};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::objects::linked::exiled_colors;
use crate::state::State;
use crate::table::{GameTable, has_dynamic_kinds};

/// The kinds of mana `slot`'s intrinsic or simple tap-for-mana abilities make when live mana
/// changes moved it out of `sources::source`, for standalone priority activations.
#[cold]
#[inline(never)]
pub(in crate::mana) fn standalone_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &crate::state::Derived<L>,
) -> u8 {
    if !crate::mana::sources::can_tap(s, t, player, slot, d) {
        return 0;
    }
    let mut kinds = s.intrinsic_mana(t, slot);
    // Which basic land type's ability is activated makes no difference where effects replace the
    // mana of each alike, so only the first is offered.
    if kinds.count_ones() > 1
        && matching(s, t, (s.controller(slot), slot))
            .is_ok_and(|changes| changes.replaces_every_kind())
    {
        kinds &= kinds.wrapping_neg();
    }
    for (ability, a) in s.abilities(t, slot) {
        let words = s.ability_words(t, slot, ability);
        if crate::table::is_simple(a)
            && !crate::continuous::ability_cost::is_raised(s, t, player, slot, a)
            && crate::mana::limits::allowed(s, t, slot, a, player, || words)
        {
            if has_dynamic_kinds(a) {
                kinds |= dynamic_kinds(s, t, slot, a, &words);
            } else {
                kinds |= a.produces().colors;
            }
        }
    }
    kinds
}

/// The current kinds of a single-term mana ability with dynamic kinds ([`has_dynamic_kinds`]).
#[cold]
#[inline(never)]
pub(in crate::mana) fn dynamic_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    words: &Words,
) -> u8 {
    let [term] = a.product() else {
        return 0;
    };
    match term.kinds {
        Kinds::CouldProduce(filter) => could_produce(s, t, s.controller(slot), filter, words),
        Kinds::ColorsCouldProduce(filter) => {
            colors_could_produce(s, t, s.controller(slot), filter, words)
        }
        // Its ability is planned apart, a set of colors at a time.
        Kinds::Fixed(_) | Kinds::DifferentColors | Kinds::PaidCouldProduce => 0,
        Kinds::ColorsOfExiledWithThis
        | Kinds::ColorsOfThis
        | Kinds::IfExiledWithThis(_)
        | Kinds::IfControlsColor(_)
        | Kinds::CommanderIdentity
        | Kinds::ColorsNotedInDraft(_)
        | Kinds::ColorsOfMatchingInGraveyard(_)
        | Kinds::ColorsAmong(_)
        | Kinds::DevotionColor
        | Kinds::DeckColors
        | Kinds::Chosen
        | Kinds::LastNoted
        | Kinds::LastNotedOf(_)
        | Kinds::Optional(_) => own_kinds(s, t, slot, term.kinds, &|| *words),
    }
}

/// The kinds of mana of `kinds` for the permanent in `slot`, but for [`Kinds::CouldProduce`],
/// which reads other permanents: none here.
pub(in crate::mana) fn own_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kinds: Kinds,
    words: &dyn Fn() -> Words,
) -> u8 {
    match kinds {
        Kinds::Fixed(bits) => bits,
        Kinds::DifferentColors => vellum_card::Colors::ALL.0,
        Kinds::ColorsOfExiledWithThis => exiled_colors(s, t, s.object_ref(slot)),
        Kinds::ColorsOfThis => s.colors(t, slot).0,
        Kinds::DeckColors => s.deck_colors(t, slot).0,
        Kinds::IfExiledWithThis(color) => {
            exiled_colors(s, t, s.object_ref(slot)) & (1 << color.index())
        }
        Kinds::IfControlsColor(color) => {
            colors_you_control(s, t, s.controller(slot), &words()) & (1 << color.index())
        }
        Kinds::CommanderIdentity => s.commander_identity(t, s.controller(slot)),
        Kinds::ColorsNotedInDraft(card) => t.draft_notes(s.controller(slot), card).colors.0,
        Kinds::ColorsOfMatchingInGraveyard(filter) => {
            s.graveyard_colors(t, s.controller(slot), *filter, &words())
        }
        Kinds::ColorsAmong(filter) => colors_among(s, t, s.controller(slot), filter, &words()),
        Kinds::Chosen => crate::mana::chosen_color(s, slot).map_or(0, |c| 1 << c.index()),
        Kinds::LastNoted => s.noted_mana(slot),
        Kinds::LastNotedOf(color) => u8::from(s.noted_mana_of(slot, color) > 0) << color.index(),
        Kinds::Optional(color) => 1 << color.index(),
        // Which colors depends on the devotion, which a payment reads color by color.
        // The cost that names the permanent it follows is ignored (see CR 106.7).
        Kinds::CouldProduce(_)
        | Kinds::ColorsCouldProduce(_)
        | Kinds::DevotionColor
        | Kinds::PaidCouldProduce => 0,
    }
}

/// The colors among the permanents `controller` controls, as [`Kinds::IfControlsColor`] reads
/// them.
pub(crate) fn colors_you_control<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    words: &Words,
) -> u8 {
    colors_among(
        s,
        t,
        controller,
        &vellum_card::effect::build::yours(),
        words,
    )
}

/// The colors among the permanents that `filter` accepts for `controller`, a bit each, as
/// [`Kinds::ColorsAmong`] reads them.
#[cold]
#[inline(never)]
pub(in crate::mana) fn colors_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    s.battlefield()
        .iter()
        .filter(|&&slot| filter.matches(s, t, slot, controller, words))
        .fold(0, |colors, &slot| colors | s.colors(t, slot).0)
}
