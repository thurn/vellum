// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyxborn Hydra {X}{G}
//! Enchantment Creature — Hydra, 0/1
//!
//! Bestow {X}{G}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Reach, trample
//! This permanent enters with X +1/+1 counters on it.
//! Enchanted creature gets +1/+1 for each +1/+1 counter on this Aura and has reach and trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The +1/+1 counters on this Aura, which the enchanted creature gets as a bonus.
const COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);

const HYDRA: Face = Printed::NyxbornHydra
    .casting(&[CastingOption::bestow(mana("{X}{G}{G}"))])
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::plus_pt_by(&COUNTERS, &COUNTERS),
                Modification::AddKeywords(Keywords::REACH.union(Keywords::TRAMPLE)),
            ],
        }),
    ]);

pub static CARD: CardDef = card(Card::NyxbornHydra, &[HYDRA, HYDRA.bestowed()]);
