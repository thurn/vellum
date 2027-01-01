//! Which characteristics a [`LayerChange`] may change, and whether its order among others matters.
//!
//! Implements: none. Describes the characteristics that continuous effects read and write.

use vellum_card::{Keywords, Layer};

use super::LayerChange;
use crate::layout::Layout;

/// A set of the characteristics continuous effects read and change, one bit each: what an
/// effect may change ([`LayerChange::writes`]) and what finding its set, its existence or
/// its amount reads, which the layers compare to find the effects that may depend on
/// others (see [CR 613.8a]). Gaining and losing abilities are apart: what a face's static
/// ability rests on is that its permanent has not lost it, which only a removal changes.
/// Only the filter or the "as long as" of an effect that begins in layer 6 or 7 reads keywords or
/// toxic.
///
/// [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Characteristics(u16);

impl Characteristics {
    pub const NONE: Characteristics = Characteristics(0);
    pub const TYPES: Characteristics = Characteristics(1);
    pub const SUBTYPES: Characteristics = Characteristics(1 << 1);
    pub const SUPERTYPES: Characteristics = Characteristics(1 << 2);
    pub const COLORS: Characteristics = Characteristics(1 << 3);
    pub const CONTROLLER: Characteristics = Characteristics(1 << 4);
    pub const PT: Characteristics = Characteristics(1 << 5);
    pub const ADDS_ABILITIES: Characteristics = Characteristics(1 << 6);
    pub const REMOVES_ABILITIES: Characteristics = Characteristics(1 << 7);
    /// The abilities that an effect lends ([`LayerChange::Lend`]), which another effect that takes
    /// the abilities of permanents lends on. What such an effect takes of a permanent's own and
    /// granted abilities needs no order: no effect that grants or removes an ability reads what
    /// was lent, and what is lent is read once every layer has applied.
    pub const LENDS_ABILITIES: Characteristics = Characteristics(1 << 8);
    /// What a filter may read of a permanent's layer results while a layer may still change it,
    /// and so what any static ability's set, "as long as" or counted amount may: never its
    /// power and toughness. The set of an effect that only changes power and toughness may read
    /// keywords too, which no effect of its layer writes.
    pub const FILTERED: Characteristics = Characteristics(
        Characteristics::TYPES.0
            | Characteristics::SUBTYPES.0
            | Characteristics::SUPERTYPES.0
            | Characteristics::COLORS.0
            | Characteristics::CONTROLLER.0,
    );
    /// What any effect may read: what a filter reads, whether a static ability's permanent has
    /// lost it, and what other effects lend. An effect that writes nothing of this, as one that
    /// changes power and toughness or grants an ability, changes nothing another reads, but for
    /// a filter that asks for a keyword or toxic in layer 6
    /// ([`crate::Capability::ReadsKeywordsInLayer6`]).
    pub const READABLE: Characteristics = Characteristics(
        Characteristics::FILTERED.0
            | Characteristics::REMOVES_ABILITIES.0
            | Characteristics::LENDS_ABILITIES.0,
    );

    #[inline]
    #[must_use]
    pub const fn union(self, other: Characteristics) -> Characteristics {
        Characteristics(self.0 | other.0)
    }

    #[inline]
    pub const fn intersects(self, other: Characteristics) -> bool {
        self.0 & other.0 != 0
    }
}

impl<L: Layout> LayerChange<L> {
    /// Whether it removes abilities of the face ([`LayerChange::LoseAllAbilities`],
    /// [`LayerChange::LoseNonManaAbilities`], [`LayerChange::LoseAbility`], and [`LayerChange::SetLandTypes`], which removes those
    /// of the rules text). Losing banding removes "bands with other" too (see CR 702.22b).
    #[inline]
    pub fn removes_abilities(self) -> bool {
        matches!(self, LayerChange::LoseKeywords(k) | LayerChange::ForbidKeywords(k)
            if k.contains(Keywords::BANDING))
            || matches!(
                self,
                LayerChange::LoseAllAbilities
                    | LayerChange::LoseNonManaAbilities
                    | LayerChange::LoseAbility(_)
                    | LayerChange::LoseThisAbility(_)
                    | LayerChange::SetLandTypes(_)
                    | LayerChange::LoseProtection
                    | LayerChange::LoseBandsWithOther
                    | LayerChange::LoseWard
                    | LayerChange::LoseLandwalk
            )
    }

    /// Whether it and `other`, applied in one layer, give the same results in either order:
    /// two equal changes, or two that only add to what a permanent has ("in addition to its
    /// other types", "gains", "gets +X/+Y"). Any change that sets or removes something may
    /// not, as "is blue" and "is red" do not. The rules ask it of permanents that entered
    /// the battlefield together, whose controllers choose the order of their timestamps only
    /// where it could change something (see [CR 613.7m]).
    ///
    /// [CR 613.7m]: https://yawgatog.com/resources/magic-rules/#R6137m
    #[inline]
    pub fn commutes_with(self, other: LayerChange<L>) -> bool {
        fn adds<L: Layout>(change: LayerChange<L>) -> bool {
            matches!(
                change,
                LayerChange::AddTypes(_)
                    | LayerChange::AddSubtype(_)
                    | LayerChange::AddKeywords(_)
                    | LayerChange::AddProtection(_)
                    | LayerChange::ProtectChosen { .. }
                    | LayerChange::Protect { .. }
                    | LayerChange::Grant(..)
                    | LayerChange::GrantAbout { .. }
                    | LayerChange::GrantEscape
                    | LayerChange::GrantRetrace
                    | LayerChange::GrantJumpStart
                    | LayerChange::GrantBeamMeUp
                    | LayerChange::GrantMiracle
                    | LayerChange::GrantDredge
                    | LayerChange::GrantMayhem
                    | LayerChange::AddEveryBasicLandType
                    | LayerChange::AddEveryNonbasicLandType
                    | LayerChange::AddEveryLandType
                    | LayerChange::GrantFlashback
                    | LayerChange::GrantToCards
                    | LayerChange::GrantEncoreForManaValue
                    | LayerChange::AddEveryCreatureType
                    | LayerChange::Lend { .. }
                    | LayerChange::LendCard { .. }
                    | LayerChange::Read {
                        layer: Layer::Ability,
                        ..
                    }
                    | LayerChange::AddColors(_)
                    | LayerChange::ModifyPt(..)
            )
        }
        self == other || (adds(self) && adds(other))
    }

    /// The characteristics it may change ([`Characteristics`]), for the layers' search for
    /// effects that depend on others (see [CR 613.8a]): "An effect is said to “depend on” another
    /// if (a) it's applied in the same layer (and, if applicable, sublayer) as the other
    /// effect; (b) applying the other would change the text or the existence of the first
    /// effect, what it applies to, or what it does to any of the things it applies to; and
    /// (c) neither effect is from a characteristic-defining ability or both are from
    /// characteristic-defining abilities."
    ///
    /// [CR 613.8a]: https://yawgatog.com/resources/magic-rules/#R6138a
    #[inline]
    pub fn writes(self) -> Characteristics {
        match self {
            LayerChange::Control(_) => Characteristics::CONTROLLER,
            // A filter that reads a name asks the state, not the layers.
            LayerChange::SetName(_) => Characteristics::NONE,
            // A card type removed takes the subtypes that go with it (see CR 205.1a).
            LayerChange::AddTypes(_) | LayerChange::RemoveTypes(_) | LayerChange::SetTypes(_) => {
                Characteristics::TYPES.union(Characteristics::SUBTYPES)
            }
            LayerChange::AddSupertypes(_) | LayerChange::RemoveSupertypes(_) => {
                Characteristics::SUPERTYPES
            }
            // A land that becomes a basic land type gains its mana ability (see CR 305.6).
            // One that loses its land types loses their mana abilities, which change no static
            // ability, as `LoseKeywords` below.
            LayerChange::AddSubtype(_)
            | LayerChange::AddEveryBasicLandType
            | LayerChange::AddEveryLandType
            | LayerChange::LoseLandTypes => {
                Characteristics::SUBTYPES.union(Characteristics::ADDS_ABILITIES)
            }
            LayerChange::SetSubtype(_)
            | LayerChange::RemoveSubtype(_)
            | LayerChange::LoseCreatureTypes
            | LayerChange::AddEveryCreatureType
            | LayerChange::AddEveryNonbasicLandType
            // "Has the creature types of [a card]".
            | LayerChange::Read {
                layer: Layer::Type, ..
            } => Characteristics::SUBTYPES,
            LayerChange::SetLandTypes(_) => Characteristics::SUBTYPES
                .union(Characteristics::ADDS_ABILITIES)
                .union(Characteristics::REMOVES_ABILITIES),
            LayerChange::LoseLandwalk => {
                Characteristics::ADDS_ABILITIES.union(Characteristics::REMOVES_ABILITIES)
            }
            LayerChange::SetColors(_) | LayerChange::AddColors(_) => Characteristics::COLORS,
            // A keyword has no effect in the layers, so losing one ends no static ability:
            // like a grant, it changes only which keywords the permanent has, which an effect of
            // the same layer reads only in a game with `Capability::ReadsKeywordsInLayer6`.
            // Nor does losing protection from a color.
            LayerChange::AddKeywords(_)
            | LayerChange::LoseKeywords(_)
            | LayerChange::ForbidKeywords(_)
            | LayerChange::LoseProtectionFrom(_)
            | LayerChange::AddProtection(_)
            | LayerChange::ProtectChosen { .. }
            | LayerChange::Protect { .. }
            | LayerChange::Grant(..)
            | LayerChange::GrantAbout { .. }
            | LayerChange::GrantEscape
            | LayerChange::GrantRetrace
            | LayerChange::GrantJumpStart
            | LayerChange::GrantBeamMeUp
            | LayerChange::GrantMiracle
            | LayerChange::GrantDredge
            | LayerChange::GrantMayhem
            | LayerChange::GrantFlashback
            | LayerChange::GrantToCards
            | LayerChange::GrantEncoreForManaValue
            | LayerChange::Read {
                layer: Layer::Ability,
                ..
            } => Characteristics::ADDS_ABILITIES,
            LayerChange::Lend { .. } | LayerChange::LendCard { .. } => {
                Characteristics::ADDS_ABILITIES.union(Characteristics::LENDS_ABILITIES)
            }
            LayerChange::LoseAllAbilities
            | LayerChange::LoseNonManaAbilities
            | LayerChange::LoseAbility(_)
            | LayerChange::LoseThisAbility(_)
            | LayerChange::LoseProtection
            | LayerChange::LoseBandsWithOther
            | LayerChange::LoseWard => Characteristics::REMOVES_ABILITIES,
            LayerChange::DefinedPower(_)
            | LayerChange::DefinedToughness(_)
            | LayerChange::DefinedPt(..)
            | LayerChange::SetBasePt(..)
            | LayerChange::SetStickerPt(..)
            | LayerChange::SetBasePower(_)
            | LayerChange::SetBaseToughness(_)
            | LayerChange::ModifyPt(..)
            | LayerChange::SwitchPt
            | LayerChange::Read { .. } => Characteristics::PT,
        }
    }
}
