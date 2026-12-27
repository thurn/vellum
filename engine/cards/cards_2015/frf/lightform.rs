// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightform {1}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, it becomes an Aura with enchant creature. Manifest the top card of
//! your library and attach this enchantment to it. (To manifest a card, put it onto the battlefield
//! face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature
//! card.)
//! Enchanted creature has flying and lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lightform
    .abilities(&[
        when_enters(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Aura),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
            Effect::manifest_top(&Players::You, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::LIFELINK),
            )],
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
