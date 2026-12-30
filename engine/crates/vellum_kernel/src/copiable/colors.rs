//! Colors before and after characteristic-defining abilities.
//!
//! Implements: none. Reads printed color definitions and copiable values.

use vellum_card::{Colors, CopyChange, Words};

use super::Copiable;
use super::additions::{Addition, AdditionList};
use crate::fixed::Full;
use crate::ids::CardId;
use crate::layout::Layout;
use crate::table::{Capability, GameTable};

impl<L: Layout> Copiable<L> {
    /// The color without effects other than copy effects and characteristic-defining
    /// abilities, which function everywhere (see [CR 604.3]).
    ///
    /// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
    #[inline]
    pub fn colors(self, t: &GameTable) -> Colors {
        let colors = self.base_colors(t);
        if t.can(Capability::DefinesColor) {
            self.keywords(t).define_colors(colors)
        } else {
            colors
        }
    }

    /// Colors before layer 5 (see [CR 105.2]): "An object can be one or more of the five
    /// colors, or it can be no color at all." Use the face's colors unless a copy exception
    /// sets them (see CR 707.9b).
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    #[inline]
    pub(crate) fn base_colors(self, t: &GameTable) -> Colors {
        if self.additions.is_empty() {
            self.printed_colors(t)
        } else {
            self.colors_of_additions(t)
        }
    }

    /// [`Copiable::base_colors`] of values with exceptions. An exception's color words read as
    /// printed, or as the copier's text changes read them when it made the copy
    /// ([`super::ReadColors`]).
    #[cold]
    #[inline(never)]
    fn colors_of_additions(self, t: &GameTable) -> Colors {
        let changes = (self.additions.iter().enumerate()).flat_map(|(place, addition)| {
            (addition.changes(t).iter()).map(move |change| (place, addition, change))
        });
        // An exception that adds colors keeps the printed ones, those of the mana cost and color
        // indicator. Devoid is not copied (`Copiable::with_keyword_additions`; see CR 707.9d):
        // "any characteristic-defining ability (see rule 604.3) of the object being copied that
        // defines that characteristic is not copied."
        // A token whose color its creator chose has that one, which later exceptions change as they
        // do a printed one. So does one whose creator's color words a text change changed.
        let chosen =
            (self.chosen_qualities().map(|(color, _)| color)).or_else(|| self.own_colors_read());
        changes.fold(
            chosen.unwrap_or_else(|| self.printed_colors(t)),
            |colors, (place, addition, change)| match *change {
                CopyChange::Colors(set) => {
                    (self.read.at(place)).unwrap_or_else(|| set.read(&Words::NONE))
                }
                CopyChange::AddColors(add) => {
                    colors.union((self.read.at(place)).unwrap_or_else(|| add.read(&Words::NONE)))
                }
                // The first copier's colors, kept beside the exception where they weren't those
                // printed on it.
                CopyChange::KeepColors => {
                    (self.read.at(place)).unwrap_or_else(|| printed_on(addition, t))
                }
                CopyChange::PowerToughness(..)
                | CopyChange::SourcePowerToughness
                | CopyChange::GroupPowerToughness
                | CopyChange::HalfLastPowerToughnessUp
                | CopyChange::AddSubtype(_)
                | CopyChange::AddCardTypes(_)
                | CopyChange::SetCardTypes(_)
                | CopyChange::Name(_)
                | CopyChange::WithoutSupertypes(_)
                | CopyChange::StartingLoyalty(_)
                | CopyChange::StartingLoyaltyOfSacrificed
                | CopyChange::WithSupertypes(_)
                | CopyChange::CreatureType(_)
                | CopyChange::OnlySubtype(_)
                | CopyChange::Has(_)
                | CopyChange::WithoutSoulbond
                | CopyChange::WithoutManaCost
                | CopyChange::IfCreature { .. }
                | CopyChange::IfNotCreature(_)
                | CopyChange::AddKeywords(_) => colors,
            },
        )
    }
    /// [`Copiable::with_addition_read`] for the permanent whose copiable values are `copier`, which
    /// becomes a copy with these values or enters as one: an exception that says it doesn't copy
    /// the color ([`CopyChange::KeepColors`]) keeps the colors `copier` has (see [CR 707.9c]):
    /// "Some copy effects specifically state that they don’t copy certain characteristics and the
    /// affected objects instead retain their original values."
    ///
    /// # Errors
    ///
    /// [`Full`] past what the layout holds ([`Layout::Additions`]).
    ///
    /// [CR 707.9c]: https://yawgatog.com/resources/magic-rules/#R7079c
    pub fn with_addition_of(
        self,
        addition: Addition<L::Card>,
        t: &GameTable,
        words: &Words,
        copier: Copiable<L>,
    ) -> Result<Copiable<L>, Full> {
        if !keeps_colors(addition, t) {
            return self.with_addition_read(addition, t, words);
        }
        let own = copier.colors(t);
        let kept = (own != printed_on(addition, t)).then_some(own);
        self.with_addition_colored(addition, t, words, kept)
    }
}

/// Whether the exception `addition` says that the copy keeps its own color.
fn keeps_colors<C: CardId>(addition: Addition<C>, t: &GameTable) -> bool {
    (addition.changes(t).iter()).any(|change| matches!(change, CopyChange::KeepColors))
}

/// The colors printed on the face that lists the exception `addition`.
fn printed_on<C: CardId>(addition: Addition<C>, t: &GameTable) -> Colors {
    t.def(addition.card()).face(addition.face()).colors
}
