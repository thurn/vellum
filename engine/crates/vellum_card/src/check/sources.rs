//! Which instructions need their ability's source object.

use crate::effect::{Effect, Objects};

/// Whether `effect` needs its ability's source object (`Resolution::needed_source` in
/// `vellum_rules`), so a dungeon room, an emblem's ability or a designation's ability cannot
/// use it ([`Malformed::NeedsSource`]).
pub(super) const fn needs_source(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::DealDamage { .. }
            | Effect::DealDamageSplit {
                from: Objects::This,
                ..
            }
            | Effect::MarkAbilityUsed
            | Effect::FlipCoin(_)
            | Effect::ExileLinked(_)
            | Effect::Dig {
                take: crate::Taken::ExiledOneOfEachType,
                ..
            }
            | Effect::ExileUntilThisLeaves(_)
            | Effect::Mutate(_)
            | Effect::Search {
                found: crate::Found::ExileWithThis,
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
