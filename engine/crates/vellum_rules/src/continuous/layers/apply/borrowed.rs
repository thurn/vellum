//! The keywords, the protections and the creature types that a static ability takes from cards in
//! exile or in graveyards: "As long as a card exiled with [this] has flying, equipped creature has flying."
//!
//! Implements: none. An ability borrowed is one the effect adds in layer 6 (see CR 613.1f).
//!
//! Creature types are set in layer 4 (see CR 613.1d).

use vellum_card::{Filter, Keywords, LentFrom, Modification, Objects, Types};
use vellum_kernel::derive::Rederive;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::memos::LinkKind;
use vellum_kernel::protection;

use super::filtering::passes;
use super::{Reader, for_each_member};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AbilityMask as _, LayerChange, State, Zone};
use crate::table::GameTable;

/// The face-up cards that `by`'s ability borrows from, as `from` names them (see CR 607.2a).
fn lenders<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    from: LentFrom,
    by: Reader,
) -> Bitboard<L::Slot> {
    // Permanents, by what the layers before left them.
    if let LentFrom::Battlefield(filter) = from {
        return (s.battlefield().iter().enumerate())
            .filter(|&(i, _)| passes(s, t, filter, i, by))
            .map(|(_, &slot)| slot)
            .collect();
    }
    let source = by.at.map(|at| s.object_ref(s.battlefield()[at]));
    let (pool, filter) = match from {
        LentFrom::ExiledWithThis(filter) => (
            source.map_or(Bitboard::EMPTY, |source| {
                let (card, _) = s.definition(source.slot).record(t);
                s.referred_to(t, card, s.exiled_by_abilities_of(source))
            }),
            filter,
        ),
        LentFrom::Graveyards(filter) => (s.in_zone(Zone::Graveyard), filter),
        LentFrom::Exile(filter) => (s.in_zone(Zone::Exile), filter),
        LentFrom::LastChosen => (
            source.map_or(Bitboard::EMPTY, |source| {
                s.linked(LinkKind::LastChosen, source)
            }),
            Filter::Any,
        ),
        LentFrom::ChosenPermanent | LentFrom::Battlefield(_) => {
            unreachable!("the definition check refuses keywords borrowed from a chosen permanent")
        }
        LentFrom::LibraryTop(_) => {
            unreachable!("the definition check refuses keywords borrowed from a library")
        }
        LentFrom::Carried => {
            unreachable!("the definition check refuses keywords borrowed from a carried card")
        }
        LentFrom::Target(_) => {
            unreachable!("the definition check refuses keywords borrowed from a target")
        }
        LentFrom::DelvePayment => {
            unreachable!("the permanent remembers the keywords, not the cards")
        }
        LentFrom::RemovedFromDraft(_) => {
            unreachable!("the game's setup holds the keywords, and the cards are in no zone")
        }
    };
    pool.filter(|slot| {
        !s.object(slot).face().is_face_down() && filter.matches(s, t, slot, by.you, &by.words)
    })
}

/// The keywords from `keywords` that any card in `from` has on its front face, or that any permanent
/// in `from` has as layer 6 has it so far, for [`Modification::BorrowKeywords`] (see CR 607.2a,
/// CR 613.1f).
pub(super) fn borrow_keywords<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    keywords: Keywords,
    from: LentFrom,
    by: Reader,
) -> Keywords {
    if from == LentFrom::DelvePayment {
        return by.at.map_or(Keywords::NONE, |at| {
            asked_of(keywords, s.delved_keywords(s.battlefield()[at]))
        });
    }
    // "If you removed a creature card with flying from the draft": what the player who controls the
    // permanent removed, so nothing for one who drafted none (see CR 109.5).
    if let LentFrom::RemovedFromDraft(card) = from {
        return asked_of(keywords, t.removed_draft_keywords(by.you, card));
    }
    let of_permanents = matches!(from, LentFrom::Battlefield(_));
    lenders(s, t, from, by)
        .one_per_stack()
        .fold(Keywords::NONE, |borrowed, slot| {
            if of_permanents {
                let had = (s.battlefield_position(slot))
                    .map_or(Keywords::NONE, |at| s.rows()[at].keywords);
                return borrowed.union(asked_of(keywords, had));
            }
            borrowed.union(asked_of(keywords, printed_keywords(s, t, slot)))
        })
}

/// The keywords on the front face of the card in `slot`, in exile or a graveyard; none for what
/// is no card.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed front face of cards in exile or graveyards for borrowed keywords"
)]
pub(in crate::continuous) fn printed_keywords<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Keywords {
    s.card_def(t, slot).map_or(Keywords::NONE, |def| {
        def.face(vellum_card::FaceIx::FRONT).keywords
    })
}

/// "Hexproof from each of its colors" ([`Modification::HexproofFromOwnColors`]) of the permanent in
/// `slot`, by the colors layer 5 left it, which nothing in layer 6 changes (see CR 613.1e).
pub(super) fn own_hexproof<L: Layout>(s: &Rederive<'_, L>, slot: L::Slot) -> Keywords {
    let at =
        (s.battlefield_position(slot)).expect("a layer changes a permanent on the battlefield");
    Keywords::hexproof_from(s.rows()[at].colors)
}

/// Those of the keywords `asked` for that cards with the keywords `had` lend.
pub(in crate::continuous) fn asked_of(asked: Keywords, had: Keywords) -> Keywords {
    let matched = Keywords(had.0 & asked.0);
    // See CR 702.11f: an effect referring to "hexproof" refers to any hexproof ability,
    // including "hexproof from [quality]". An ability that lists the qualities borrows each as
    // it is.
    if asked.contains(Keywords::HEXPROOF)
        && !asked.hexproof_from_quality()
        && had.hexproof_from_quality()
    {
        return matched.union(Keywords::HEXPROOF);
    }
    matched
}

/// The cards that `change`, a part of a static ability of `source`, borrows protection from, if it
/// is a [`Modification::BorrowProtection`].
#[inline]
pub(in crate::continuous::layers) fn borrows_protection<L: Layout>(
    t: &GameTable,
    source: L::Card,
    change: LayerChange<L>,
) -> Option<&'static LentFrom> {
    if let Some(Apart::Protection(from)) = gives_apart(t, source, change) {
        Some(from)
    } else {
        None
    }
}

/// What a part of a static ability gives abilities from, where each permanent it affects is given
/// them apart from the other changes of its layer.
#[derive(Clone, Copy)]
pub(super) enum Apart {
    /// Protection borrowed from cards ([`Modification::BorrowProtection`]).
    Protection(&'static LentFrom),
    /// The abilities of the ability stickers on objects ([`Modification::StickerAbilities`]).
    Stickers(&'static Objects),
}

/// What `change`, a part of a static ability of `source`, gives apart. It looks the ability up once
/// for all of them, because every game reads its layers all the time and few give any of these.
#[inline]
pub(super) fn gives_apart<L: Layout>(
    t: &GameTable,
    source: L::Card,
    change: LayerChange<L>,
) -> Option<Apart> {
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
    let given = spec.modifications[usize::from(part)];
    if let Modification::BorrowProtection(from) = given {
        Some(Apart::Protection(from))
    } else if let Modification::StickerAbilities(on) = given {
        Some(Apart::Stickers(on))
    } else {
        None
    }
}

/// The permanents that `change`, a part of a static ability of `source`, borrows protection from any
/// color from, if it is a [`Modification::BorrowColorProtection`].
#[inline]
pub(in crate::continuous::layers) fn borrows_colors<L: Layout>(
    t: &GameTable,
    source: L::Card,
    change: LayerChange<L>,
) -> Option<&'static LentFrom> {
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
    if let Modification::BorrowColorProtection(from) = spec.modifications[usize::from(part)] {
        Some(from)
    } else {
        None
    }
}

/// The change that gives protection from each color that a permanent in `from` has protection from as
/// layer 6 has it so far ([`Modification::BorrowColorProtection`], see CR 702.16a). Any other quality
/// is no color.
#[cold]
#[inline(never)]
pub(super) fn protecting_colors<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    from: &LentFrom,
    by: Option<Reader>,
) -> LayerChange<L> {
    let by = by.expect("a static ability that borrows has a reader");
    let lenders = lenders(s, t, *from, by);
    let colors =
        s.colors_so_far(&|s| crate::replacement::protection::colors_lent_by(s, t, lenders));
    LayerChange::AddProtection(protection::Protections::from_colors(colors))
}

/// Gives each permanent in `members` every protection that a card in `from` has on its front face
/// ([`Modification::BorrowProtection`]), from the same quality (see CR 702.16a).
#[cold]
#[inline(never)]
pub(super) fn protect<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    members: Bitboard<L::Slot>,
    from: &LentFrom,
    by: Option<Reader>,
) -> Result<(), Full> {
    let by = by.expect("a static ability that borrows has a reader");
    let lenders = lenders(s, t, *from, by);
    for_each_member(s, members, |s, i| {
        let to = s.battlefield()[i];
        for lender in lenders.one_per_stack().sorted(|slot| slot) {
            let (card, _) = s.definition(lender).record(t);
            let bits = protection::borrowed(t, card, to, &mut |row| {
                let k = s.add_grant(row)?;
                let d = &mut s.results()[i];
                d.granted = d.granted.with_row(k).ok_or(Full::here())?;
                Ok(())
            })?;
            let d = &mut s.results()[i];
            d.protection = d.protection.union(bits);
        }
        Ok(())
    })
}

/// Gives each permanent in `members` that is a creature the creature types of the last creature card
/// exiled with the permanent whose ability `by` reads, in place of its own
/// ([`Modification::CopyCreatureTypesFrom`]). See CR 205.1a: "when an effect sets one or more of an
/// object's subtypes, the new subtype(s) replaces any existing subtypes from the appropriate set".
#[cold]
#[inline(never)]
pub(super) fn creature_types<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    members: Bitboard<L::Slot>,
    by: Option<Reader>,
) -> Result<(), Full> {
    let at = by.and_then(|by| by.at).map(|at| s.battlefield()[at]);
    let Some(card) = at.and_then(|at| s.last_exiled_creature(t, s.object_ref(at))) else {
        return Ok(());
    };
    let given = s
        .subtypes_now(t, card)
        .of_types(t.subtypes(), Types::CREATURE);
    for_each_member(s, members, |s, i| {
        let d = &mut s.results()[i];
        if d.types.intersects(Types::CREATURE.union(Types::KINDRED)) {
            let kept = d.subtypes.without_types(t.subtypes(), Types::CREATURE);
            d.subtypes = kept.union(given);
        }
        Ok(())
    })
}
