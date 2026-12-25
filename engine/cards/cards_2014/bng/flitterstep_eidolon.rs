// Generated from the card store by `just card header`: notes go below the end marker.
//! Flitterstep Eidolon {1}{U}
//! Enchantment Creature — Spirit, 1/1
//!
//! Bestow {5}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature can't be blocked.
//! Enchanted creature gets +1/+1 and can't be blocked.
// End of the generated card header.
// Provisional (unread fbdcc3432951, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::FlitterstepEidolon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .casting(&[CastingOption::bestow(mana("{5}{U}"))]);

pub static CARD: CardDef = card(Card::FlitterstepEidolon, &[FACE, FACE.bestowed()]);
