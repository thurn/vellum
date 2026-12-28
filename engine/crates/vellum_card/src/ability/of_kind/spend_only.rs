//! The restriction a spell puts on which mana may be spent to cast it.

use crate::ability::{Ability, AbilityKind};
use crate::ids::ZoneSet;
use crate::{Supertypes, Types};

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
            of_kind: OfKind::SpendOnlyManaFrom(types, Supertypes::NONE),
            zones: ZoneSet::STACK,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "Spend only mana produced by basic lands to cast this spell": by permanents with the
    /// supertype "basic" and the card type "land" as each was when it made the mana ([CR 106.3],
    /// [CR 205.4a]). The ability functions on the stack (see CR 113.6e). Imperiosaur.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    /// [CR 205.4a]: https://yawgatog.com/resources/magic-rules/#R2054a
    pub const fn spend_only_mana_from_basic_lands() -> Ability {
        Ability {
            of_kind: OfKind::SpendOnlyManaFrom(Types::LAND, Supertypes::BASIC),
            zones: ZoneSet::STACK,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The card types of the permanents whose mana alone may be spent to cast this spell
    /// ([`Ability::spend_only_mana_from`]), if it limits its mana.
    #[inline]
    pub const fn spends_only_mana_from(&self) -> Option<Types> {
        if let OfKind::SpendOnlyManaFrom(types, Supertypes::NONE) = self.of_kind {
            Some(types)
        } else {
            None
        }
    }

    /// Whether only mana produced by basic lands may be spent to cast this spell
    /// ([`Ability::spend_only_mana_from_basic_lands`]).
    #[inline]
    pub const fn spends_only_mana_from_basic_lands(&self) -> bool {
        matches!(
            self.of_kind,
            OfKind::SpendOnlyManaFrom(Types::LAND, Supertypes::BASIC)
        )
    }
}
