// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthbind {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, if enchanted creature has flying, this Aura deals 2 damage to that
//! creature and this Aura gains "Enchanted creature loses flying."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FLIES: Condition = Condition::Is(Objects::AttachedTo, Filter::Keywords(Keywords::FLYING));

pub static CARD: CardDef = Printed::Earthbind
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(Objects::AttachedTo),
                amount: Amount::Fixed(2),
            },
            modify(this(), &[Modification::grant(0)], Duration::Indefinite),
        ]))
        .only_if(&FLIES),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::LoseKeywords(Keywords::FLYING)],
    })])
    .card();
