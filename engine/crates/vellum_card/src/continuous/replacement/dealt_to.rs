//! Replacements of the damage that would be dealt to a player or to the permanent with the
//! ability.

use super::{Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{Objects, Players};

impl Replacement {
    /// "Prevent all damage that would be dealt to [players]" (Glacial Chasm, Solitary
    /// Confinement), "you" being the permanent's controller.
    pub const fn prevents_damage_to(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::PreventAll,
        }
    }

    /// "If damage would be dealt to [this permanent], prevent that damage and put that many
    /// [kind] counters on it." (Anti-Venom, Horrifying Healer)
    pub const fn prevents_damage_for_counters(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndAddCounters(kind),
        }
    }

    /// "All damage that would be dealt to [players] is dealt to [objects] instead"
    /// ([`Rewrite::DealtTo`]), "you" being the permanent's controller: With Great Power's
    /// "All damage that would be dealt to you is dealt to enchanted creature instead."
    pub const fn redirects_damage(players: Players, to: Objects) -> Replacement {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::DealtTo(to),
        }
    }
}
