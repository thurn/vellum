//! The doors of a Room, and the two sets of characteristics its definition has beside its
//! printed halves.

use crate::ability::Ability;
use crate::definition::{Face, FaceIx, FaceUse};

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
    /// of both halves. `abilities` are those of the left half followed by those of the right
    /// ([`joined`]). [`crate::room!`] calls this.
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

/// The abilities of the left half of a Room followed by those of the right.
///
/// # Panics
///
/// As the definition compiles, if `N` is not the number of abilities of both.
pub const fn joined<const N: usize>(left: &[Ability], right: &[Ability]) -> [Ability; N] {
    assert!(
        N == left.len() + right.len(),
        "the joined list holds the abilities of both halves"
    );
    let mut all = [Ability::spell(); N];
    let mut i = 0;
    while i < N {
        all[i] = if i < left.len() {
            left[i]
        } else {
            right[i - left.len()]
        };
        i += 1;
    }
    all
}

/// The definition of a Room from its name and its two halves, left first. It adds the
/// characteristics the permanent has with both doors unlocked and with neither
/// ([`crate::Shape::Room`](crate::definition::Shape::Room)). A macro, because the length of the
/// joined list of abilities is a constant only where the halves are constants.
#[macro_export]
macro_rules! room {
    ($name:expr, $left:expr, $right:expr $(,)?) => {{
        // The names of items in a macro are not hygienic, so a card file's own must differ. A
        // half is a `static`, since the temporaries of a `const` that names a token's `static`
        // do not live as long as the program.
        static ROOM_LEFT: $crate::Face = $left;
        static ROOM_RIGHT: $crate::Face = $right;
        static ROOM_ABILITIES: [$crate::Ability;
            ROOM_LEFT.abilities.len() + ROOM_RIGHT.abilities.len()] =
            $crate::definition::joined(ROOM_LEFT.abilities, ROOM_RIGHT.abilities);
        $crate::card_with_shape(
            $name,
            $crate::definition::Shape::Room,
            &[
                ROOM_LEFT,
                ROOM_RIGHT,
                $crate::Face::both_doors($name, &ROOM_LEFT, &ROOM_RIGHT, &ROOM_ABILITIES),
                $crate::Face::locked(&ROOM_LEFT),
            ],
        )
    }};
}
