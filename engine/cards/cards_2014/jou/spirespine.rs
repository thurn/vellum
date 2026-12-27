// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirespine {2}{G}
//! Enchantment Creature — Beast, 4/1
//!
//! Bestow {4}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature blocks each combat if able.
//! Enchanted creature gets +4/+1 and blocks each combat if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::Spirespine
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(Objects::This),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .casting(&[CastingOption::bestow(mana("{4}{G}"))]);

pub static CARD: CardDef = card(Card::Spirespine, &[FACE, FACE.bestowed()]);
