//! The card types and subtypes copiable values have with the exceptions of the copy effects that
//! made them.
//!
//! Implements: none. The parent module declares the rules of copy exceptions.

use vellum_card::{CopyChange, FaceIx, Keywords, Types, Words};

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
    /// exceptions add are [`Copiable::excepted_subtypes`], and those a token has where a text change
    /// changed its creator's words are [`Copiable::own_subtypes`].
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
        self.with_excepted_subtypes(t, self.own_subtypes(t, &Words::NONE))
    }

    /// `printed`, the subtypes these values have before any exception ([`Copiable::own_subtypes`]),
    /// with those the exceptions add (CR 707.9b). The layers pass them read through the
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
            Some((_, None)) => printed.with_unnamed_creature_type(),
            None => printed,
        };
        // What a subtype word reads as is of the same card type as the word.
        let with = |subtypes: GameSubtypes, printed, read| match read {
            None => subtypes.with(t.subtypes(), printed),
            Some(Some(n)) => subtypes.with_numbered(n),
            Some(None) => subtypes.with_unnamed_creature_type(),
        };
        (self.additions.iter().enumerate())
            .flat_map(|(place, addition)| self.changes_read(place, addition, t))
            .fold(printed, |subtypes, (change, read)| match *change {
                CopyChange::AddSubtype(subtype) if types.intersects(subtype.card_type()) => {
                    with(subtypes, subtype, read)
                }
                // See CR 205.1a: "when an effect sets one or more of an object's subtypes, the new
                // subtype(s) replaces any existing subtypes from the appropriate set".
                CopyChange::CreatureType(subtype) if types.intersects(subtype.card_type()) => {
                    let others = subtypes.without_types(t.subtypes(), subtype.card_type());
                    with(others, subtype, read)
                }
                // "The token loses any non-Alien subtypes it has": those of every card type go,
                // and the named one stays if the copy can have it (see CR 205.3d).
                CopyChange::OnlySubtype(subtype) if types.intersects(subtype.card_type()) => {
                    with(GameSubtypes::NONE, subtype, read)
                }
                CopyChange::OnlySubtype(_) => GameSubtypes::NONE,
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
                | CopyChange::GroupPowerToughness
                | CopyChange::HalfLastPowerToughnessUp
                | CopyChange::Colors(_)
                | CopyChange::AddColors(_)
                | CopyChange::KeepColors
                | CopyChange::WithoutSupertypes(_)
                | CopyChange::StartingLoyalty(_)
                | CopyChange::StartingLoyaltyOfSacrificed
                | CopyChange::WithSupertypes(_)
                | CopyChange::Has(_)
                | CopyChange::WithoutSoulbond
                | CopyChange::WithoutManaCost
                | CopyChange::IfCreature { .. }
                | CopyChange::IfNotCreature(_)
                | CopyChange::AddKeywords(_) => subtypes,
            })
    }
}
