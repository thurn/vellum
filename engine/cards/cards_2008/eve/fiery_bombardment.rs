// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Bombardment {1}{R}
//! Enchantment
//!
//! Chroma — {2}, Sacrifice a creature: This enchantment deals damage to any target equal to the
//! number of red mana symbols in the sacrificed creature's mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FieryBombardment
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::sacrifice(creature())]))
            .recipient_first()
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaSymbols {
                    objects: Objects::Paid(CostAction::Sacrifice),
                    colors: Colors::RED,
                },
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
