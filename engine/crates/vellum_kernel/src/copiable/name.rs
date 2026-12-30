//! The name among an object's copiable values.
//!
//! Implements: none. Reads the copy exceptions that the parent module's rules define.

use vellum_card::CopyChange;

use super::Copiable;
use super::additions::AdditionList as _;
use crate::layout::Layout;
use crate::table::GameTable;

impl<L: Layout> Copiable<L> {
    /// The name of the face that is up (see [CR 712.6a], see [CR 712.6d]), or the one a copy's
    /// exception gives it ([`CopyChange::Name`]); none, the empty string, for a face-down
    /// permanent (see CR 708.2a). For values with no exception, one test more than the face's
    /// own name.
    ///
    /// [CR 712.6a]: https://yawgatog.com/resources/magic-rules/#R7126a
    /// [CR 712.6d]: https://yawgatog.com/resources/magic-rules/#R7126d
    #[inline]
    pub fn name(self, t: &GameTable) -> &'static str {
        match self.excepted_name(t) {
            Some(name) => name,
            None => t.def(self.card).face_name(self.face),
        }
    }

    /// The name the last exception that sets one sets, if one does (see [CR 707.9b]): "The
    /// final set of values for that characteristic becomes part of the copiable values of the
    /// copy." So a copy of a copy has the name too, unless its own exception sets another.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    #[inline]
    pub fn excepted_name(self, t: &GameTable) -> Option<&'static str> {
        if self.additions.is_empty() || self.face.is_face_down() {
            None
        } else {
            self.name_of_additions(t)
        }
    }

    /// [`Copiable::excepted_name`] of values with exceptions.
    #[cold]
    #[inline(never)]
    fn name_of_additions(self, t: &GameTable) -> Option<&'static str> {
        // See CR 111.4: "If the spell or ability doesn’t specify the name of the token, its name is
        // the same as its subtype(s) plus the word “Token.”"
        let of_its_type = (self.chosen_qualities())
            .and_then(|(_, creature_type)| t.subtypes().subtype(creature_type?))
            .map(vellum_card::Subtype::token_name)
            .or_else(|| self.name_read(t));
        self.additions
            .iter()
            .flat_map(|addition| addition.changes(t))
            .fold(of_its_type, |name, change| match *change {
                CopyChange::Name(set) => Some(set),
                CopyChange::PowerToughness(..)
                | CopyChange::SourcePowerToughness
                | CopyChange::GroupPowerToughness
                | CopyChange::HalfLastPowerToughnessUp
                | CopyChange::Colors(_)
                | CopyChange::AddColors(_)
                | CopyChange::KeepColors
                | CopyChange::AddSubtype(_)
                | CopyChange::AddCardTypes(_)
                | CopyChange::SetCardTypes(_)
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
                | CopyChange::AddKeywords(_) => name,
            })
    }
}
