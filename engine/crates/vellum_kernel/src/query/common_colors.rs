//! The most common color among all permanents, and the colors of the last spell cast this turn.
//!
//! Implements: none. Counts the colors that the layers settle (see CR 105.2).

use vellum_card::{Colors, Span};

use crate::layout::{Layout, UnsignedNumber as _};
use crate::seating::Seating as _;
use crate::state::{Count, ObjectRef, State};
use crate::table::GameTable;

/// The colors that no other color is more common than among `permanents`, each entry a permanent's
/// colors and how many permanents it stands for. A permanent counts once for each of its colors
/// (see [CR 105.2]): "An object can be one or more of the five colors, or it can be no color at
/// all." With no colored permanent there are none.
///
/// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
#[cold]
#[inline(never)]
pub fn most_common_among(permanents: &mut dyn Iterator<Item = (Colors, u64)>) -> Colors {
    let mut counts = [0u64; Colors::EACH.len()];
    for (colors, copies) in permanents {
        for (count, color) in counts.iter_mut().zip(Colors::EACH) {
            if colors.intersects(color) {
                *count = count.saturating_add(copies);
            }
        }
    }
    let most = counts.into_iter().max().unwrap_or(0).max(1);
    (counts.into_iter().zip(Colors::EACH))
        .filter(|&(count, _)| count == most)
        .fold(Colors::NONE, |common, (_, color)| common.union(color))
}

/// Whether `color` alone is the most common color among `permanents`: more of them have it than have
/// any other color ([`vellum_card::Condition::ChosenColorMostCommon`]). False with no color.
#[cold]
#[inline(never)]
pub fn is_most_common_alone(
    color: Colors,
    permanents: &mut dyn Iterator<Item = (Colors, u64)>,
) -> bool {
    color != Colors::NONE && most_common_among(permanents) == color
}

impl<L: Layout> State<L> {
    /// Whether the color that the permanent `source` chose as it entered is more common than any
    /// other among the nontoken permanents that the player it chose controls now
    /// ([`vellum_card::Condition::ChosenColorMostCommon`]). A permanent that has left keeps its
    /// choices ([`State::chosen_by`]).
    #[cold]
    pub fn chosen_color_most_common(&self, t: &GameTable, source: ObjectRef<L>) -> bool {
        let color = match self.chosen_by(source, vellum_card::ChosenKind::Color) {
            Some(crate::chosen::ChosenValue::Color(color)) => color,
            _ => Colors::NONE,
        };
        let player = self.still_playing(self.chosen_by(source, vellum_card::ChosenKind::Player));
        let Some(player) = player else {
            return false;
        };
        let theirs = (self.battlefield().iter())
            .filter(|&&slot| self.controller(slot) == player && !self.object(slot).is_token());
        is_most_common_alone(color, &mut theirs.map(|&slot| (self.colors(t, slot), 1)))
    }

    /// The most common color among all permanents now, tokens included, with every color tied for
    /// it ([`most_common_among`]).
    pub fn most_common_colors(&self, t: &GameTable) -> Colors {
        let permanents = self.battlefield().iter();
        most_common_among(
            &mut permanents.map(|&slot| (self.colors(t, slot), self.multiplicity(slot))),
        )
    }

    /// The colors of the spell most recently cast this turn, whoever cast it, as it became cast.
    /// None before the turn's first spell, after a colorless one, and in a game no card of which
    /// asks ([`Count::LastSpellColors`]).
    #[cold]
    #[inline(never)]
    pub fn last_spell_colors(&self, t: &GameTable) -> Colors {
        // Only its caster has any, and a caster who has since left the game still cast it.
        (self.seating.seated())
            .in_seat_order()
            .fold(Colors::NONE, |colors, player| {
                let cast = self.counted(t, Count::LastSpellColors, Span::ThisTurn, player);
                colors.union(Colors(cast.to_u8_saturating()))
            })
    }
}
