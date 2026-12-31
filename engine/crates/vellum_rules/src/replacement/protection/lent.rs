//! The protections that a resolving effect lends: "creatures you control gain protection ... if a
//! creature you control has protection".
//!
//! Implements: none. Reads each protection a permanent has as the effect begins (see CR 702.16a).

use std::cell::{Cell, RefCell};

use vellum_card::{ChosenKind, Colors, Protection};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::effects::LayerChange;
use vellum_kernel::protection::Protections;

use super::quality::{colors_among, types_among};
use super::{Given, any_quality};
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Every protection that a permanent among `lenders` has now, each once, as the changes that give
/// it to another permanent: the colors and card types as one, and each other quality on its own
/// (see [CR 608.2h]): "If an effect requires information from the game (such as the number of
/// creatures on the battlefield), the answer is determined only once, when the effect is applied."
/// So protection from each of some colors is lent as those colors, and from a chosen quality as
/// what was chosen. "This effect doesn't remove this Aura" is said of the effect that gave the
/// lender its protection and is no part of the ability, so what is lent spares no Aura.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn lent_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    lenders: Bitboard<L::Slot>,
) -> Vec<LayerChange<L>> {
    if !s.may_protect() {
        return Vec::new();
    }
    let bits = RefCell::new(Protections::NONE);
    let others = RefCell::new(Vec::new());
    for slot in lenders.one_per_stack().sorted(|slot| slot) {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let has = s.protection(permanent);
        bits.replace_with(|bits| bits.union(has));
        any_quality(s, t, permanent, |given| {
            match settled(s, t, given) {
                Ok(more) => {
                    bits.replace_with(|bits| bits.union(more));
                }
                Err(Some(change)) if !others.borrow().contains(&change) => {
                    others.borrow_mut().push(change);
                }
                Err(_) => {}
            }
            // Each is visited.
            false
        });
    }
    let (bits, mut lent) = (bits.into_inner(), others.into_inner());
    if bits != Protections::NONE {
        lent.insert(0, LayerChange::AddProtection(bits));
    }
    lent
}

/// The colors that the permanents `lenders` have protection from now: the bits of the layer results
/// and each quality that is said by colors, such as "each of its colors". The layers ask as they
/// apply, so nothing here asks whether any effect gives protection.
pub(crate) fn colors_lent_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    lenders: Bitboard<L::Slot>,
) -> Colors {
    let colors = Cell::new(Colors::NONE);
    for slot in lenders.one_per_stack().sorted(|slot| slot) {
        let Some(permanent) = s.permanent_at(slot) else {
            continue;
        };
        let has = s.derived(slot).protection;
        colors.set(colors.get().union(has.colors()));
        any_quality(s, t, permanent, |given| {
            if let Ok(more) = settled(s, t, given) {
                colors.set(colors.get().union(more.colors()));
            }
            // Each is visited.
            false
        });
    }
    colors.get()
}

/// What `given` is protection from now: colors or card types, or else the change that gives
/// protection from its quality, if it is from anything.
fn settled<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    given: &Given<L>,
) -> Result<Protections, Option<LayerChange<L>>> {
    let reader = &given.reader;
    let colors = match given.from {
        Protection::ColorWords(colors) => colors.read(&reader.words),
        Protection::ChosenColor => {
            if let Some(ChosenValue::Color(color)) = reader.chosen(s, ChosenKind::Color) {
                color
            } else {
                return Err(None);
            }
        }
        Protection::ColorsOf(&objects) => colors_among(s, t, objects, reader),
        Protection::OutsideCommanderIdentity => s.colors_outside_commander_identity(t, reader.you),
        Protection::CardTypesOf(&objects) => {
            return Ok(Protections::from_types(types_among(s, t, objects, reader)));
        }
        Protection::From(filter) if let Some(types) = Protections::from_filter(filter) => {
            return Ok(types);
        }
        Protection::From(_)
        | Protection::ChosenName
        | Protection::PermanentsCastThisTurn
        // No bit says a mana value, so the borrower reads the set as it is.
        | Protection::ManaValuesOf(_) => {
            return Err(LayerChange::protect(
                t,
                given.from,
                reader.you,
                reader.words,
                chosen_for(s, given),
            ));
        }
        // No permanent has the first two, which an effect settles as it gives protection, and the
        // reader took the third off.
        Protection::ColorlessOrChosenColor
        | Protection::ArtifactOrChosenColor
        // A resolving effect alone says it, and settles it to colors.
        | Protection::SourceChosenColor
        | Protection::Sparing(..) => return Err(None),
    };
    Ok(Protections::from_colors(colors.minus(reader.except)))
}

/// The chosen value that the quality of `given` reads: a card name, or what its filter asks for. An
/// opponent is remembered as the player it is, and a filter that names no kind reads a player.
fn chosen_for<L: Layout>(s: &State<L>, given: &Given<L>) -> Option<ChosenValue<L>> {
    let kind = if given.from == Protection::ChosenName {
        ChosenKind::CardName
    } else if let Protection::From(filter) = given.from
        && filter.reads_chosen()
    {
        match filter.chosen_kind() {
            Some(ChosenKind::Opponent) | None => ChosenKind::Player,
            Some(kind) => kind,
        }
    } else {
        return None;
    };
    given.reader.chosen(s, kind)
}
