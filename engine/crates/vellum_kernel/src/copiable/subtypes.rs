//! The card types and subtypes copiable values have with the exceptions of the copy effects that
//! made them.
//!
//! Implements: none. The parent module declares the rules of copy exceptions.

use vellum_card::{CopyChange, FaceIx, Keywords, Types};

use super::Copiable;
use super::additions::AdditionList as _;
use crate::layout::Layout;
use crate::subtypes::GameSubtypes;
use crate::table::GameTable;

impl<L: Layout> Copiable<L> {
    /// `printed`, the card types of the face that is up, with those the exceptions add
    /// or set ([CR 707.9b]): "The final set of values for that characteristic becomes part of the
    /// copiable values of the copy." [`Copiable::types`] calls it for values with an exception.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    #[cold]
    #[inline(never)]
    pub(super) fn excepted_types(self, t: &GameTable, printed: Types) -> Types {
        (self.additions.iter())
            .flat_map(|addition| addition.changes(t))
            .fold(printed, |types, change| {
                if let CopyChange::AddCardTypes(added) = *change {
                    types.union(added)
                } else if let CopyChange::SetCardTypes(set) = *change {
                    set
                } else {
                    types
                }
            })
    }

    /// The color and the creature type that the creator of the token chose for it, if it did
    /// ([`super::additions::Addition::chosen`]).
    #[inline]
    pub(crate) fn chosen_qualities(self) -> Option<(vellum_card::Colors, Option<u8>)> {
        self.additions
            .iter()
            .find_map(super::additions::Addition::chosen_qualities)
    }

    /// The printed subtypes of the face that is up, by the game's numbers. Those a copy's
    /// exceptions add are [`Copiable::excepted_subtypes`].
    #[inline]
    pub fn subtypes(self, t: &GameTable) -> GameSubtypes {
        let subtypes = t.face_subtypes(self.card, self.face);
        if self.other_half(t).is_some() {
            subtypes.union(t.face_subtypes(self.card, FaceIx::BACK))
        } else {
            subtypes
        }
    }

    /// The subtypes of the face that is up with those the exceptions add (CR 707.9b): what
    /// layer 1 gives a copy ([`crate::State::copy_subtypes`]).
    #[cold]
    #[inline(never)]
    pub fn excepted_subtypes(self, t: &GameTable) -> GameSubtypes {
        self.with_excepted_subtypes(t, self.subtypes(t))
    }

    /// `printed`, the subtypes of the face that is up as some reader takes them, with those
    /// the exceptions add (CR 707.9b). The layers pass the face's subtypes read through the
    /// permanent's text changes. Only subtypes that match the copy's card types in layer 1
    /// can be added ([CR 205.3d]): "An object can’t gain a subtype that doesn’t correspond
    /// to one of that object’s types." An animation in layer 4 cannot make the exception apply.
    ///
    /// [CR 205.3d]: https://yawgatog.com/resources/magic-rules/#R2053d
    #[cold]
    #[inline(never)]
    pub fn with_excepted_subtypes(self, t: &GameTable, printed: GameSubtypes) -> GameSubtypes {
        let types = self.types(t);
        // A token whose creature type its creator chose has that one.
        let printed = match self.chosen_qualities() {
            Some((_, Some(n))) => printed.with_numbered(n),
            _ => printed,
        };
        self.additions
            .iter()
            .flat_map(|addition| addition.changes(t))
            .fold(printed, |subtypes, change| match *change {
                CopyChange::AddSubtype(subtype) if types.intersects(subtype.card_type()) => {
                    subtypes.with(t.subtypes(), subtype)
                }
                // See CR 205.1a: "when an effect sets one or more of an object's subtypes, the new
                // subtype(s) replaces any existing subtypes from the appropriate set".
                CopyChange::CreatureType(subtype) if types.intersects(subtype.card_type()) => {
                    (subtypes.without_types(t.subtypes(), subtype.card_type()))
                        .with(t.subtypes(), subtype)
                }
                // See CR 205.1a: "If an object’s card type is removed, the subtypes correlated with
                // that card type will remain if they are also the subtypes of a card type the
                // object currently has; otherwise, they are also removed".
                CopyChange::SetCardTypes(set) => subtypes.of_types(t.subtypes(), set),
                // "Except it has changeling": "“Changeling” means “This object is every
                // creature type.”" (see [CR 702.73a]) The ability is part of the copiable
                // values ([CR 707.9a]), so it defines the copy's creature types.
                //
                // [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
                // [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
                CopyChange::AddKeywords(added)
                    if added.intersects(Keywords::CHANGELING)
                        && types.intersects(Types::CREATURE.union(Types::KINDRED)) =>
                {
                    subtypes.with_every_creature_type()
                }
                CopyChange::AddSubtype(_)
                | CopyChange::AddCardTypes(_)
                | CopyChange::CreatureType(_)
                | CopyChange::Name(_)
                | CopyChange::PowerToughness(..)
                | CopyChange::SourcePowerToughness
                | CopyChange::Colors(_)
                | CopyChange::AddColors(_)
                | CopyChange::WithoutSupertypes(_)
                | CopyChange::StartingLoyalty(_)
                | CopyChange::StartingLoyaltyOfSacrificed
                | CopyChange::WithSupertypes(_)
                | CopyChange::Has(_)
                | CopyChange::WithoutManaCost
                | CopyChange::IfCreature { .. }
                | CopyChange::AddKeywords(_) => subtypes,
            })
    }
}
