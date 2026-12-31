//! What an object shares with another: a creature type, a land type, a color or a mana value, and
//! the permanents that a filter compares it with.
//!
//! Implements: none. Reads the subtypes of objects for the filters of its parent module.

use vellum_card::{Colors, SharedQuality, Stat, Types, Words};

use super::{Evaluate, Filter};
use crate::bitboard::Bitboard;
use crate::ids::{Seat, SlotId as _};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether some permanent that `other` accepts, for the player, words and X the whole filter is
/// read with, `shares` what [`Filter::SharesCreatureTypeWith`], [`Filter::SharesColorWith`]
/// or [`Filter::SharesLandTypeWith`] compares. Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
pub(super) fn compared<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    other: &Filter,
    (you, words, wide): (Seat, &Words, u64),
    shares: impl Fn(L::Slot) -> bool,
) -> bool {
    s.battlefield()
        .iter()
        .any(|&p| other.matches_wide(s, t, p, you, words, wide) && shares(p))
}

impl<L: Layout> State<L> {
    /// Whether one of `colors` is a color of the top card of `player`'s library
    /// ([`Filter::SharesColorWithLibraryTop`]). It is the card on top now, seen or not, as an "as
    /// long as" about it reads it, also while a spell cast from there is on the stack: only the
    /// reveal of the next card waits (see CR 401.5). Out of line: only a game with such a card
    /// comes here.
    #[cold]
    #[inline(never)]
    pub fn shares_color_with_library_top(
        &self,
        t: &GameTable,
        colors: Colors,
        player: Seat,
    ) -> bool {
        (self.library_cards_from_top(player).next())
            .is_some_and(|top| colors.intersects(self.colors(t, top)))
    }
}

/// Whether the object in `slot` has one of `qualities` in common with one of `others`
/// ([`Filter::SharesOneOf`]). Each object has what it has in the zone it is in, so a split card in
/// exile has the colors and the mana value of both its halves (see CR 709.4b), and a spell on the
/// stack has its announced X (see CR 202.3e). Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
pub fn shares_one_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    qualities: &[SharedQuality],
    others: Bitboard<L::Slot>,
) -> bool {
    // See CR 208.3: "A noncreature permanent has no power or toughness".
    let sized =
        |slot| !s.object(slot).on_battlefield() || s.types(t, slot).intersects(Types::CREATURE);
    others.iter().any(|other| {
        qualities.iter().any(|quality| match quality {
            SharedQuality::Color => s.colors(t, slot).intersects(s.colors(t, other)),
            SharedQuality::ManaValue => {
                s.filter_stat(t, slot, Stat::ManaValue) == s.filter_stat(t, other, Stat::ManaValue)
            }
            SharedQuality::PermanentType => {
                let shared = s.types(t, slot).0 & s.types(t, other).0;
                shared & Types::PERMANENT.0 != 0
            }
            SharedQuality::Power => {
                sized(slot) && sized(other) && s.power(t, slot) == s.power(t, other)
            }
            SharedQuality::Toughness => {
                sized(slot) && sized(other) && s.toughness(t, slot) == s.toughness(t, other)
            }
            // The rules answer it for a resolution, which alone asks.
            SharedQuality::ManaCouldProduce => false,
        })
    })
}

/// Whether the object in `slot` shares a creature type with the filter's source, whose slot
/// plus one is `x` ([`Filter::SharesCreatureTypeWithThis`]), as amplify asks (see [CR 702.38a]):
/// "reveal any number of cards from your hand that share a creature type with it". Each object
/// has the creature types of the zone it is in ([`creature_types`]), and a changeling has every
/// one (see [CR 702.73a]): "“Changeling” means “This object is every creature type.”" With `x` 0
/// there is no source, and nothing passes. Out of line: only a game with amplify comes here.
///
/// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
/// [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
#[cold]
#[inline(never)]
pub(super) fn shares_creature_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    x: u32,
) -> bool {
    let Some(source) = x
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok())
        .map(L::Slot::from_index)
    else {
        return false;
    };
    share_creature_type(s, t, slot, source)
}

/// Whether the objects in two slots have a creature type in common (see CR 205.3m), each with
/// the creature types of the zone it is in.
pub(super) fn share_creature_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    one: L::Slot,
    two: L::Slot,
) -> bool {
    subtypes_share_creature_type(t, creature_types(s, t, one), creature_types(s, t, two))
}

/// Whether two sets of subtypes have a creature type in common (see CR 205.3m).
///
/// A set with every creature type has also the ones no card of the game names (see CR 702.73a),
/// so it shares one with a set given such a type. Two sets each given one may have different
/// ones, so they share none.
pub fn subtypes_share_creature_type(
    t: &GameTable,
    mine: crate::subtypes::GameSubtypes,
    theirs: crate::subtypes::GameSubtypes,
) -> bool {
    let covers = |all: crate::subtypes::GameSubtypes, other: crate::subtypes::GameSubtypes| {
        all.every_creature_type() && (other.every_creature_type() || other.unnamed_creature_type())
    };
    covers(mine, theirs)
        || covers(theirs, mine)
        || t.subtypes()
            .creature_types()
            .any(|(n, _)| mine.has_creature_type(n) && theirs.has_creature_type(n))
}

/// The land types of the object in `slot` (see [CR 205.3i]): "Lands have their own unique set of
/// subtypes; these subtypes are called land types."
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
pub(super) fn land_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> crate::subtypes::GameSubtypes {
    creature_types(s, t, slot).of_types(t.subtypes(), vellum_card::Types::LAND)
}

/// The subtypes of the object in `slot` by the game's numbers: a permanent's after the layers,
/// and elsewhere its face's, through the effects that reach other zones where the game has one.
pub fn creature_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> crate::subtypes::GameSubtypes {
    if s.object(slot).on_battlefield() {
        s.derived(slot).subtypes
    } else if s.reaches_elsewhere() || t.can(crate::table::Capability::OtherZoneCharacteristics) {
        s.elsewhere(t, slot).subtypes
    } else {
        let face = s.definition(slot).face(t);
        t.subtypes().of(face.subtypes.read(&s.words_of(slot)))
    }
}
