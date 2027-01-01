//! Which instructions need the object their ability is from, and which objects can be it.

use super::Source;
use crate::DamageInstruction;
use crate::effect::{Effect, Objects};

/// Whether `effect` needs its ability's source object (`Resolution::needed_source` in
/// `vellum_rules`), so a dungeon room or a designation's ability cannot use it, and an emblem's
/// only to deal damage ([`Malformed::NeedsSource`]).
const fn needs_source(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::DealDamage { .. }
            | Effect::Damage(
                DamageInstruction::DealDamageToEach { .. }
                    | DamageInstruction::DealDamageExcess { .. }
                    | DamageInstruction::DealDamageUnpreventable { .. }
                    | DamageInstruction::DealDamageUnstoppable { .. }
                    | DamageInstruction::DealDamageSplit {
                        from: Objects::This,
                        ..
                    }
                    | DamageInstruction::DamageTargetAndCreatures { .. }
                    | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
            )
            | Effect::Keyword(
                crate::KeywordEffect::DestroyThenDamageByPower { .. }
                    | crate::KeywordEffect::ExcessToController { .. }
                    | crate::KeywordEffect::Champion { .. }
                    | crate::KeywordEffect::ExileOnResolve(_)
                    | crate::KeywordEffect::DoublingFlips { .. }
            )
            | Effect::MarkAbilityUsed
            | Effect::FlipCoin(_)
            | Effect::Throw(_)
            | Effect::Choice(
                crate::ChoiceEffect::FlipCoinsRange(_)
                    | crate::ChoiceEffect::FlipPair { .. }
                    | crate::ChoiceEffect::FlipForOpponents { .. }
                    | crate::ChoiceEffect::FlipUntilLossOrStop { .. }
                    | crate::ChoiceEffect::SecretPlayerVote { .. }
                    | crate::ChoiceEffect::SecretBinary { .. }
            )
            | Effect::ExileLinked(_)
            | Effect::Dig {
                take: crate::Taken::ExiledOneOfEachType,
                ..
            }
            | Effect::ExileUntilThisLeaves(_)
            | Effect::Bring(crate::Bring::ExileUntilLeaves { .. })
            | Effect::PhaseOutUntilThisLeaves { .. }
            | Effect::Mutate(_)
            | Effect::Search {
                found: crate::Found::ExileWithThis | crate::Found::DifferentNamesExileWithThis,
                ..
            }
            | Effect::SearchZones {
                found: crate::Found::ExileWithThis,
                ..
            }
            | Effect::PutOntoBattlefield(
                crate::PutOnto {
                    attacking: Some(_),
                    ..
                } | crate::PutOnto { linked: true, .. }
            )
    )
}

impl Source {
    /// Whether `effect` needs a source this is not. "This emblem deals 3 damage to any target"
    /// has the emblem as the source of the damage (see
    /// [CR 113.7](https://yawgatog.com/resources/magic-rules/#R1137)). What else needs a source
    /// needs a permanent or a card.
    pub(super) const fn is_missing_for(self, effect: &Effect) -> bool {
        needs_source(effect)
            && match self {
                Self::None => true,
                Self::Emblem => !matches!(
                    effect,
                    Effect::DealDamage { .. }
                        | Effect::Damage(
                            DamageInstruction::DealDamageExcess { .. }
                                | DamageInstruction::DealDamageUnpreventable { .. }
                                | DamageInstruction::DealDamageUnstoppable { .. }
                                | DamageInstruction::DealDamageSplit { .. }
                                | DamageInstruction::DamageTargetAndCreatures { .. }
                                | DamageInstruction::DealDamageToPlayerOrPlaneswalker { .. }
                        )
                        | Effect::Keyword(
                            crate::KeywordEffect::DestroyThenDamageByPower { .. }
                                | crate::KeywordEffect::ExcessToController { .. }
                        )
                ),
                Self::Object | Self::ProposedSpell => false,
            }
    }
}
