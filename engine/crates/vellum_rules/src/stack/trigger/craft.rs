//! Matches "when this creature is exiled from the battlefield while you're activating a craft
//! ability" ([`TriggerEvent::ExiledToCraft`](vellum_card::TriggerEvent::ExiledToCraft)) against
//! the permanents exiled, before they move (see CR 603.10a).
//!
//! Implements: none. Matches triggers under the rules declared by its parent module.
//!
//! A craft ability's cost exiles the permanent it is on and then its materials (see CR 702.167a),
//! and a mana ability activated to pay its mana may exile a permanent too: Rest in Peace exiles
//! the creature that Phyrexian Altar sacrifices. Market Gnome's ruling: "in some uncommon cases,
//! the ability will also trigger if Market Gnome is exiled while you're activating mana abilities
//! as part of paying for that craft ability."

use super::{Departure, keep_last_known, look_back, visit_kind};
use crate::bitboard::Bitboard;
use crate::card::{Ability, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Reason};
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Matches the permanents of `exiled`, each with the zone it leaves, if a craft ability is being
/// activated and its permanent has not been exiled yet: that permanent itself, or one that a mana
/// ability exiles. From then on only the materials are left to exile ([`craft_materials`]), and a
/// permanent exiled after the ability was activated matches nothing.
#[cold]
#[inline(never)]
pub(super) fn match_exiled_while_activating<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    exiled: &(impl Iterator<Item = (L::Slot, Zone)> + Clone),
) -> Result<(), Full> {
    let activating = s.stack().last().is_some_and(|entry| {
        entry.ability_in(t).is_some_and(Ability::is_craft)
            && (entry.object()).is_some_and(|source| s.permanent(source).is_some())
    });
    if !activating {
        return Ok(());
    }
    let mut permanents = Bitboard::EMPTY;
    for (slot, from) in exiled.clone() {
        if from == Zone::Battlefield {
            permanents.insert(slot);
        }
    }
    craft_materials(s, t, permanents)
}

/// Matches the permanents among `objects`, which the activation of a craft ability is about to
/// exile. Each is exiled at the same time, so each sees the others. A card in a graveyard is no
/// permanent, and triggers nothing.
#[cold]
#[inline(never)]
pub(crate) fn craft_materials<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if !objects.contains(slot) {
            continue;
        }
        let object = s.object_ref(slot);
        let waiting = s.triggers().len();
        visit_kind(
            s,
            t,
            EventKind::ExiledToCraft,
            &mut |s, trigger, of, words| {
                let to = Zone::Exile;
                let own = words.unwrap_or_else(|| {
                    (of.source).map_or(Words::NONE, |source| s.words_of(source.slot))
                });
                let left = Departure {
                    object,
                    to,
                    reason: Reason::Exile,
                };
                look_back(s, t, trigger, of, &own, left, words.is_some())
            },
        )?;
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}
