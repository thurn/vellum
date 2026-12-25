// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Terrible Secrets {3}{B}
//! Creature — Spirit, 3/4
//!
//! When this creature enters, if you control an artifact and an enchantment, you draw a card and
//! you gain 1 life.
// End of the generated card header.
// Provisional (unread d605c68a4744, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTerribleSecrets
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::All(&[
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]))
        .effect(&sequence(&[draw(you(), 1), gain_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
