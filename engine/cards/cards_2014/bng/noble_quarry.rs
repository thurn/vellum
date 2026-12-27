// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Quarry {2}{G}
//! Enchantment Creature — Unicorn, 1/1
//!
//! Bestow {5}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! All creatures able to block this creature or enchanted creature do so.
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE: Face = Printed::NobleQuarry
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .casting(&[CastingOption::bestow(mana("{5}{G}"))]);

pub static CARD: CardDef = card(Card::NobleQuarry, &[FACE, FACE.bestowed()]);
