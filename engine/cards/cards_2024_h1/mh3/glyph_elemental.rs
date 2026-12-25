// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph Elemental {1}{W}
//! Enchantment Creature — Elemental, 2/2
//!
//! Bestow {1}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this permanent.
//! Enchanted creature gets +1/+1 for each +1/+1 counter on this Aura.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The +1/+1 counters on this Aura, which the enchanted creature gets as a bonus.
const COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);

const ELEMENTAL: Face = Printed::GlyphElemental
    .casting(&[CastingOption::bestow(mana("{1}{W}"))])
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&COUNTERS, &COUNTERS)],
        }),
    ]);

pub static CARD: CardDef = card(Card::GlyphElemental, &[ELEMENTAL, ELEMENTAL.bestowed()]);
