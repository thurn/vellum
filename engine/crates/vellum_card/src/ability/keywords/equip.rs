//! Equip ([CR 702.6a]): "Equip is an activated ability of Equipment cards. 'Equip [cost]'
//! means '[Cost]: Attach this permanent to target creature you control. Activate only as a
//! sorcery.'" And the equip abilities that name a quality ([CR 702.6c]): "Such restrictions
//! usually appear in the form "Equip [quality]" or "Equip [quality] creature." These equip
//! abilities may legally target only a creature that's controlled by the player activating
//! the ability and that has the chosen quality. Additional restrictions for an equip ability
//! don't restrict what the Equipment may be attached to." And equip planeswalker ([CR 702.6e]):
//! ""Equip planeswalker" is a variant of the equip ability."
//!
//! [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a
//! [CR 702.6c]: https://yawgatog.com/resources/magic-rules/#R7026c
//! [CR 702.6e]: https://yawgatog.com/resources/magic-rules/#R7026e

use crate::characteristics::{Colors, Subtype, Supertypes, Types};
use crate::cost::Cost;
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::index::SpecIx;
use crate::mana::ManaCost;
use crate::phrases::creature_you_control;
use crate::target::{TargetKind, TargetSpec};

use super::{ATTACH_TO_TARGET, Ability, Behavior, Timing};

/// Equip's target: "target creature you control" (CR 702.6a).
const EQUIP_TARGET: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    creature_you_control(),
)];

/// "A creature is worthy if it's a legendary non-Villain that's red and/or white."
const WORTHY: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Not(&Filter::Subtype(Subtype::Villain)),
    Filter::Colors(Colors::RED.union(Colors::WHITE)),
]);

/// Equip worthy's target: a worthy creature you control (CR 702.6c).
const WORTHY_TARGET: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        WORTHY,
    ]),
)];

/// Equip planeswalker's target: "target planeswalker you control" (CR 702.6e).
const PLANESWALKER_TARGET: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]),
)];

/// Equip planeswalker's effect: "Attach this permanent to target planeswalker ... as though that
/// planeswalker were a creature."
const EQUIP_PLANESWALKER: Effect = Effect::EquipPlaneswalker(Objects::Target(SpecIx::new(0)));

impl Ability {
    /// Equip ([CR 702.6a](https://yawgatog.com/resources/magic-rules/#R7026a)): "Equip is an
    /// activated ability of Equipment cards. 'Equip [cost]' means '[Cost]: Attach this
    /// permanent to target creature you control. Activate only as a sorcery.'"
    pub const fn equip(mana: ManaCost) -> Ability {
        Ability::equip_quality(&EQUIP_TARGET, mana)
    }

    /// "Equip—[cost]" where the cost has parts that are not mana, as "Equip—Pay 3 life." does
    /// ([CR 702.6a]). "Equip {X}, where X is its mana value" is the part
    /// [`crate::CostPart::GenericMana`] of [`crate::Amount::ManaValue`] of [`Objects::This`].
    ///
    /// [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a
    pub const fn equip_for(cost: Cost) -> Ability {
        Ability::activated(cost)
            .targeting(&EQUIP_TARGET)
            .effect(&ATTACH_TO_TARGET)
            .as_a_sorcery()
    }

    /// "Equip [quality] [cost]" (see CR 702.6c): equip whose target is `target`, the creature
    /// you control of [`creature_you_control`] with one quality added after its two parts in
    /// its [`Filter::All`]: a creature subtype, as Dúnedain Blade's "Equip Human {1}", or a
    /// supertype, as Blackblade Reforged's "Equip legendary creature {3}". A [`Filter::AnyOf`] of
    /// several subtypes is any one of them, as Robe of the Archmagi's "Equip Shaman, Warlock, or
    /// Wizard {1}" says. The card declares
    /// the target as a static, since a `const fn` can't build the filter's slice from a
    /// parameter. The quality limits only the target: an Equipment stays attached to a
    /// creature that later loses it.
    pub const fn equip_quality(target: &'static [TargetSpec; 1], mana: ManaCost) -> Ability {
        Ability::activated(Cost::mana(mana))
            .targeting(target)
            .effect(&ATTACH_TO_TARGET)
            .as_a_sorcery()
    }

    /// "Equip worthy [cost]" (see CR 702.6c), whose quality is [`WORTHY`].
    pub const fn equip_worthy(mana: ManaCost) -> Ability {
        Ability::equip_quality(&WORTHY_TARGET, mana)
    }

    /// "Equip planeswalker [cost]" ([CR 702.6e]): ""Equip planeswalker [cost]" means "[Cost]:
    /// Attach this permanent to target planeswalker you control as though that planeswalker
    /// were a creature. Activate only as a sorcery."" An Equipment stays attached only to a
    /// creature (see CR 301.5c), so it needs another ability that makes its host one, as Luxior,
    /// Giada's Gift has.
    ///
    /// [CR 702.6e]: https://yawgatog.com/resources/magic-rules/#R7026e
    pub const fn equip_planeswalker(mana: ManaCost) -> Ability {
        Ability::activated(Cost::mana(mana))
            .targeting(&PLANESWALKER_TARGET)
            .effect(&EQUIP_PLANESWALKER)
            .as_a_sorcery()
    }

    /// Whether this is an equip ability ([CR 702.6a]): "'Equip [cost]' means '[Cost]: Attach
    /// this permanent to target creature you control. Activate only as a sorcery.'", with no
    /// quality or one its line can say ([`Ability::equip_quality_filter`]), or equip
    /// planeswalker, a variant of it (see CR 702.6e). Reconfigure's first ability attaches its
    /// permanent too, but is not one.
    ///
    /// [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a
    pub const fn is_equip(&self) -> bool {
        self.equips_a_creature() || self.is_equip_planeswalker()
    }

    /// Whether this is an equip ability whose target is a creature: any but equip planeswalker.
    pub const fn equips_a_creature(&self) -> bool {
        self.equip_quality_filter().is_some()
    }

    /// Whether this is equip planeswalker ([`Ability::equip_planeswalker`]).
    pub const fn is_equip_planeswalker(&self) -> bool {
        matches!(self.body, Behavior::Data(Effect::EquipPlaneswalker(_)))
    }

    /// The quality an equip ability names (see CR 702.6c): `Some(None)` for "Equip [cost]",
    /// `Some(Some(quality))` for "Equip Human", "Equip Shaman, Warlock, or Wizard", "Equip
    /// legendary creature" or "Equip commander", and `None` for
    /// an ability that is no equip ability, or names a quality its line can't say.
    pub const fn equip_quality_filter(&self) -> Option<Option<&'static Filter>> {
        match self.equip_qualities() {
            Some([]) => Some(None),
            Some(
                [
                    quality @ (Filter::SubtypeWord(_)
                    | Filter::Supertypes(_)
                    | Filter::Token
                    | Filter::Commander),
                ],
            ) => Some(Some(quality)),
            Some([quality @ Filter::All(parts)]) if is_worthy(parts) => Some(Some(quality)),
            Some([quality @ Filter::AnyOf(types)]) if are_subtypes(types) => Some(Some(quality)),
            Some(_) | None => None,
        }
    }

    /// The parts of an equip ability's target filter after "creature you control", or `None`
    /// for an ability of another shape. The definition check refuses parts that
    /// [`Ability::equip_quality_filter`] can't say ([`crate::Malformed::EquipQuality`]).
    pub(crate) const fn equip_qualities(&self) -> Option<&'static [Filter]> {
        if !(matches!(
            self.body,
            Behavior::Data(Effect::Attach {
                objects: Objects::This,
                to: Objects::Target(_),
            })
        ) && matches!(self.timing, Timing::Sorcery)
            && !self.is_reconfigure())
        {
            return None;
        }
        let [spec] = self.targets() else {
            return None;
        };
        let Filter::All(parts) = spec.filter else {
            return None;
        };
        match parts.split_at_checked(2) {
            Some(([Filter::Types(creature), Filter::Whose(Players::You)], qualities))
                if creature.0 == Types::CREATURE.0 =>
            {
                Some(qualities)
            }
            Some(_) | None => None,
        }
    }
}

/// Whether `types` are two or more creature types, any one of which an equip ability takes.
const fn are_subtypes(types: &[Filter]) -> bool {
    let mut i = 0;
    while i < types.len() {
        if !matches!(types[i], Filter::SubtypeWord(_)) {
            return false;
        }
        i += 1;
    }
    types.len() > 1
}

/// Whether `parts` are those of [`WORTHY`].
const fn is_worthy(parts: &[Filter]) -> bool {
    let [
        Filter::Supertypes(legendary),
        Filter::Not(Filter::SubtypeWord(villain)),
        Filter::ColorWords(colors),
    ] = parts
    else {
        return false;
    };
    legendary.0 == Supertypes::LEGENDARY.0
        && matches!(villain.printed(), Subtype::Villain)
        && colors.printed().0 == Colors::RED.union(Colors::WHITE).0
}
