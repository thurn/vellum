//! The doors of a Room, and the two sets of characteristics its definition has beside its
//! printed halves.

use crate::ability::Ability;
use crate::definition::{CardDef, Face, FaceIx, FaceUse, Shape, card_with_shape};

/// A door of a Room: "A door is a half of that permanent" ([CR 709.5j]).
///
/// [CR 709.5j]: https://yawgatog.com/resources/magic-rules/#R7095j
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Door {
    Left,
    Right,
}

impl Door {
    /// Both doors, in the order printed.
    pub const BOTH: [Door; 2] = [Door::Left, Door::Right];

    /// The face of the half that this door is.
    #[inline]
    pub const fn face(self) -> FaceIx {
        match self {
            Door::Left => FaceIx::FRONT,
            Door::Right => FaceIx::BACK,
        }
    }

    /// The other door of the same Room.
    #[inline]
    #[must_use]
    pub const fn other(self) -> Door {
        match self {
            Door::Left => Door::Right,
            Door::Right => Door::Left,
        }
    }

    /// Whether this door of a Room with the face `up` is unlocked.
    #[inline]
    pub const fn is_unlocked(self, up: FaceIx) -> bool {
        up.0 == self.face().0 || up.0 == FaceIx::FUSED.0
    }

    /// The face up of a Room that has `up` once this door is unlocked too.
    #[inline]
    #[must_use]
    pub const fn unlock(self, up: FaceIx) -> FaceIx {
        if self.other().is_unlocked(up) {
            FaceIx::FUSED
        } else {
            self.face()
        }
    }

    /// The face up of a Room that has `up` once this door is locked.
    #[inline]
    #[must_use]
    pub const fn lock(self, up: FaceIx) -> FaceIx {
        if self.other().is_unlocked(up) {
            self.other().face()
        } else {
            FaceIx::LOCKED
        }
    }
}

impl Face {
    /// A Room with both doors unlocked ([CR 709.5]): it has "the name, mana cost, or rules text"
    /// of both halves. `abilities` are those of the left half followed by those of the right.
    /// [`doors`] calls this.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if both halves grant abilities or list copy exceptions: an
    /// ability names those by index, and one list would then hold two under one index.
    ///
    /// [CR 709.5]: https://yawgatog.com/resources/magic-rules/#R7095
    #[must_use]
    pub const fn both_doors(
        name: &'static str,
        left: &Self,
        right: &Self,
        abilities: &'static [Ability],
    ) -> Self {
        assert!(
            left.grants.is_empty() || right.grants.is_empty(),
            "only one half of a Room can list `.grants(..)`: their indexes would clash with both doors unlocked"
        );
        assert!(
            left.excepts.is_empty() || right.excepts.is_empty(),
            "only one half of a Room can list `.excepts(..)`: their indexes would clash with both doors unlocked"
        );
        Self {
            name,
            cost: left.cost.plus(right.cost),
            has_mana_cost: true,
            supertypes: left.supertypes,
            types: left.types,
            subtypes: left.subtypes,
            colors: left.colors.union(right.colors),
            keywords: left.keywords.union(right.keywords),
            grants: if left.grants.is_empty() {
                right.grants
            } else {
                left.grants
            },
            excepts: if left.excepts.is_empty() {
                right.excepts
            } else {
                left.excepts
            },
            use_of_face: FaceUse::Doors,
            abilities,
            ..Self::EMPTY
        }
    }

    /// A Room with neither door unlocked, of a half that has the shared type line
    /// ([CR 709.5a]): "Each half of a split card with a shared type line shares the types and
    /// subtypes listed on that card's shared type line." It has no name, mana cost or rules
    /// text (see CR 709.5).
    ///
    /// [CR 709.5a]: https://yawgatog.com/resources/magic-rules/#R7095a
    #[must_use]
    pub const fn locked(half: &Self) -> Self {
        Self {
            supertypes: half.supertypes,
            types: half.types,
            subtypes: half.subtypes,
            use_of_face: FaceUse::Doors,
            ..Self::EMPTY
        }
    }

    /// Whether this is a Room with both doors unlocked or with neither.
    #[inline]
    pub const fn is_doors(&self) -> bool {
        matches!(self.use_of_face, FaceUse::Doors)
    }
}

/// The most abilities the two halves of a Room have together. [`halves`] refuses a Room with
/// more as its definition compiles: raise this for a card that prints more.
const MOST_ABILITIES: usize = 8;

/// The two printed halves of a Room, and the abilities of both ([`halves`]).
#[derive(Clone, Copy, Debug)]
pub struct Halves {
    left: Face,
    right: Face,
    /// The abilities of the left half followed by those of the right, then unused places. The
    /// array has one length for every Room, because the length of an array that a `const fn`
    /// returns cannot depend on its arguments.
    abilities: [Ability; MOST_ABILITIES],
    /// How many of `abilities` the halves have.
    count: usize,
}

/// The two halves of a Room, left first, for [`doors`].
///
/// # Panics
///
/// As the definition compiles, if the halves have more than eight abilities together.
#[must_use]
pub const fn halves(left: Face, right: Face) -> Halves {
    let split = left.abilities.len();
    let count = split + right.abilities.len();
    assert!(
        count <= MOST_ABILITIES,
        "the halves of this Room have more abilities than `MOST_ABILITIES` in `vellum_card`'s `definition/room.rs`: raise it"
    );
    let mut abilities = [Ability::spell(); MOST_ABILITIES];
    let mut i = 0;
    while i < count {
        abilities[i] = if i < split {
            left.abilities[i]
        } else {
            right.abilities[i - split]
        };
        i += 1;
    }
    Halves {
        left,
        right,
        abilities,
        count,
    }
}

/// The four faces of the Room `name` ([`Shape::Room`]): its two halves, then the characteristics
/// the permanent has with both doors unlocked and with neither.
#[must_use]
pub const fn doors(name: &'static str, halves: &'static Halves) -> [Face; 4] {
    let Halves { left, right, .. } = halves;
    let (abilities, _) = halves.abilities.split_at(halves.count);
    [
        *left,
        *right,
        Face::both_doors(name, left, right, abilities),
        Face::locked(left),
    ]
}

/// The definition of a Room, named as its [`doors`] are. A card file writes
/// `room(&doors(name, &halves(left, right)))`: each `&` is written there because a `const fn`
/// cannot return a `'static` borrow of a value it computes.
///
/// # Panics
///
/// As the definition compiles, if a face says something that no game could carry out
/// ([`CardDef::check`]).
#[must_use]
pub const fn room(doors: &'static [Face; 4]) -> CardDef {
    card_with_shape(doors[FaceIx::FUSED.get() as usize].name, Shape::Room, doors)
}
