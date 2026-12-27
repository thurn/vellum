// Generated from the card store by `just card header`: notes go below the end marker.
//! Sightless Brawler {1}{W}
//! Enchantment Creature — Human Warrior, 3/2
//!
//! Bestow {4}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature can't attack alone.
//! Enchanted creature gets +3/+2 and can't attack alone.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::SightlessBrawler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Alone {
                attack: true,
                block: false,
                creatures: Objects::This,
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Alone {
                attack: true,
                block: false,
                creatures: Objects::AttachedTo,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .casting(&[CastingOption::bestow(mana("{4}{W}"))]);

pub static CARD: CardDef = card(Card::SightlessBrawler, &[FACE, FACE.bestowed()]);
