//! The restriction a spell puts on which mana may be spent to cast it.

use crate::Types;
use crate::ability::{Ability, AbilityKind};
use crate::ids::ZoneSet;

use super::OfKind;

impl Ability {
    /// "Spend only mana produced by creatures to cast this spell": by permanents of one of
    /// `types`, as each was when it made the mana ([CR 106.3]): "If mana is produced by an ability,
    /// the source of that mana is the source of that ability". A card in a hand that makes mana is
    /// no permanent. The ability functions on the stack (see CR 113.6e), so it says nothing of
    /// casting another card. Myr Superion.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    pub const fn spend_only_mana_from(types: Types) -> Ability {
        Ability {
            of_kind: OfKind::SpendOnlyManaFrom(types),
            zones: ZoneSet::STACK,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The card types of the permanents whose mana alone may be spent to cast this spell
    /// ([`Ability::spend_only_mana_from`]), if it limits its mana.
    #[inline]
    pub const fn spends_only_mana_from(&self) -> Option<Types> {
        if let OfKind::SpendOnlyManaFrom(types) = self.of_kind {
            Some(types)
        } else {
            None
        }
    }
}
