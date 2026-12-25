// Generated from the card store by `just card header`: notes go below the end marker.
//! Detective's Phoenix {2}{R}
//! Enchantment Creature — Phoenix, 2/2
//!
//! Bestow—{R}, Collect evidence 6. (To pay this bestow cost, pay {R} and exile cards with total
//! mana value 6 or greater from your graveyard.)
//! Flying, haste
//! Enchanted creature gets +2/+2 and has flying and haste.
//! You may cast this card from your graveyard using its bestow ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PHOENIX: Face = Printed::DetectivesPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .casting(&[CastingOption::Bestow {
        cost: mana("{R}"),
        parts: &[CostPart::collect_evidence(6)],
    }])
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
            ],
        }),
        Ability::cast_self_using(Zone::Graveyard, OptionKind::Bestow),
    ]);

pub static CARD: CardDef = card(Card::DetectivesPhoenix, &[PHOENIX, PHOENIX.bestowed()]);
