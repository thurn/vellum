// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarled Scarhide {B}
//! Enchantment Creature — Minotaur, 2/1
//!
//! Bestow {3}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature can't block.
//! Enchanted creature gets +2/+1 and can't block.
// End of the generated card header.
// Provisional (unread 9127bdf028e8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::GnarledScarhide
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .casting(&[CastingOption::bestow(mana("{3}{B}"))]);

pub static CARD: CardDef = card(Card::GnarledScarhide, &[FACE, FACE.bestowed()]);
