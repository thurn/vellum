//! "Has all abilities of ability stickers on [objects]" ([`Modification::StickerAbilities`]).
//!
//! Implements: none. Finds the stickers whose abilities layer 6 gives (see CR 613.1f).

use vellum_card::{Modification, Zone};
use vellum_kernel::derive::Rederive;

use super::Reader;
use crate::bitboard::Bitboard;
use crate::card::Objects;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{GrantRow, GrantSource, LayerChange, ZoneKey};
use crate::table::GameTable;

/// The objects whose ability stickers `change`, a part of a static ability of `source`, gives the
/// abilities of, if it is a [`Modification::StickerAbilities`].
#[inline]
pub(super) fn gives<L: Layout>(
    t: &GameTable,
    source: L::Card,
    change: LayerChange<L>,
) -> Option<&'static Objects> {
    let LayerChange::Read {
        layer: vellum_card::Layer::Ability,
        face,
        ability,
        part,
    } = change
    else {
        return None;
    };
    let spec = super::super::granted::read_by::<L>(t, source, face, ability).layer()?;
    if let Modification::StickerAbilities(on) = spec.modifications[usize::from(part)] {
        Some(on)
    } else {
        None
    }
}

/// Gives each permanent in `members` every ability printed on the ability stickers on the objects
/// `on`, one row of the table of grants for each. The stickers are read and not what the objects have,
/// so an object that lost the ability gives it all the same (see CR 123.7a), and what an effect like
/// this one gave an object is not given on.
#[cold]
#[inline(never)]
pub(super) fn grant_printed<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    members: Bitboard<L::Slot>,
    on: &Objects,
    (by, granter): (Option<Reader>, Option<GrantSource<L>>),
) -> Result<(), Full> {
    let (Some(by), Some(granter)) = (by, granter) else {
        unreachable!("only a static ability of a permanent gives the abilities of stickers");
    };
    if !s.has_sheets() {
        return Ok(());
    }
    let bearers = bearers(s, on, by);
    for &bearer in s.in_game_order(t, bearers)?.as_slice() {
        for given in s.sticker_grants(t, bearer) {
            let row = GrantRow {
                card: given.card,
                grant: given.grant,
                source: granter,
            };
            super::grant(s, members, row)?;
        }
    }
    Ok(())
}

/// The objects that `on` names for `by`: the card check lets it name only what no layer but the one
/// for control changes: this permanent, and what "you" own on the battlefield or in a graveyard.
fn bearers<L: Layout>(s: &Rederive<'_, L>, on: &Objects, by: Reader) -> Bitboard<L::Slot> {
    let this = (by.at).map_or(Bitboard::EMPTY, |at| Bitboard::single(s.battlefield()[at]));
    if let Objects::Other(on) = on {
        bearers(s, on, by) & !this
    } else if let Objects::And(one, other) = on {
        bearers(s, one, by) | bearers(s, other, by)
    } else if let Objects::All { zone, .. } = on {
        if *zone == Zone::Graveyard {
            s.zone(ZoneKey::Of(by.you, Zone::Graveyard))
        } else {
            (s.battlefield().iter().copied())
                .filter(|&slot| s.object(slot).owner() == Some(by.you))
                .fold(Bitboard::EMPTY, |all, slot| all | Bitboard::single(slot))
        }
    } else {
        this
    }
}
