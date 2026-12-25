// Generated from the card store by `just card header`: notes go below the end marker.
//! Triton Wavebreaker {U}
//! Enchantment Creature — Merfolk Wizard, 1/1
//!
//! Bestow {1}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! As long as this permanent is a creature, it has prowess. (Whenever you cast a noncreature spell,
//! this creature gets +1/+1 until end of turn.)
//! Enchanted creature gets +1/+1 and has prowess.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WAVEBREAKER: Face = Printed::TritonWavebreaker
    .casting(&[CastingOption::bestow(mana("{1}{U}"))])
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(Objects::This, creature())),
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::prowess()]);

pub static CARD: CardDef = card(
    Card::TritonWavebreaker,
    &[WAVEBREAKER, WAVEBREAKER.bestowed()],
);
