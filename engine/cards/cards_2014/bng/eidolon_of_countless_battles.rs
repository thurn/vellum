// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Countless Battles {1}{W}{W}
//! Enchantment Creature — Spirit, 0/0
//!
//! Bestow {2}{W}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature and enchanted creature each get +1/+1 for each creature you control and +1/+1 for
//! each Aura you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_COUNT: Amount = Amount::Count(&permanents(Filter::All(&[creature(), yours()])));
const AURA_COUNT: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    yours(),
])));
const MODS: &[Modification] = &[
    Modification::ModifyPtBy {
        power: &CREATURE_COUNT,
        toughness: &CREATURE_COUNT,
        signs: PtSigns::Plus,
    },
    Modification::ModifyPtBy {
        power: &AURA_COUNT,
        toughness: &AURA_COUNT,
        signs: PtSigns::Plus,
    },
];

const FACE: Face = Printed::EidolonOfCountlessBattles
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: MODS,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: MODS,
        }),
    ])
    .casting(&[CastingOption::bestow(mana("{2}{W}{W}"))]);

pub static CARD: CardDef = card(Card::EidolonOfCountlessBattles, &[FACE, FACE.bestowed()]);
