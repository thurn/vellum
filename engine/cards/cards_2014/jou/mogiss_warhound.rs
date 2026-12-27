// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogis's Warhound {1}{R}
//! Enchantment Creature — Dog, 2/2
//!
//! Bestow {2}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature attacks each combat if able.
//! Enchanted creature gets +2/+2 and attacks each combat if able.
// End of the generated card header.
// Provisional (unread 446291b690b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::MogissWarhound
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .casting(&[CastingOption::bestow(mana("{2}{R}"))]);

pub static CARD: CardDef = card(Card::MogissWarhound, &[FACE, FACE.bestowed()]);
