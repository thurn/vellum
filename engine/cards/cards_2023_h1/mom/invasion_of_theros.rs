// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Theros {2}{W}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, search your library for an Aura, God, or Demigod card, reveal it, put it
//! into your hand, then shuffle.
//!
//! Ephara, Ever-Sheltering
//! Legendary Enchantment Creature — God, 4/4
//!
//! Ephara has lifelink and indestructible as long as you control at least three other enchantments.
//! Whenever another enchantment you control enters, draw a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfTheros,
    PrintedShape::InvasionOfTheros,
    &[
        Printed::InvasionOfTheros
            .abilities(&[
                Ability::siege(),
                when_enters(&search(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::Subtype(Subtype::God),
                        Filter::Subtype(Subtype::Demigod),
                    ]),
                    Found::RevealToHand,
                )),
            ])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])]),
        Printed::EpharaEverSheltering.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ])))),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                )),
                modifications: &[Modification::AddKeywords(
                    Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
                )],
            }),
            Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
        ]),
    ],
);
