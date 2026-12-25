// Generated from the card store by `just card header`: notes go below the end marker.
//! Zur, Eternal Schemer {W}{U}{B}
//! Legendary Creature — Human Wizard, 1/4
//!
//! Flying
//! Enchantment creatures you control have deathtouch, lifelink, and hexproof.
//! {1}{W}: Target non-Aura enchantment you control becomes a creature in addition to its other
//! types and has base power and base toughness each equal to its mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZurEternalSchemer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::AddKeywords(Keywords::LIFELINK),
                Modification::AddKeywords(Keywords::HEXPROOF),
            ],
        }),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetBasePt(
                        &Amount::ManaValue(target()),
                        &Amount::ManaValue(target()),
                    ),
                ],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
