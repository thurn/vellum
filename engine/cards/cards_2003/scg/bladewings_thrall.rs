// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladewing's Thrall {2}{B}{B}
//! Creature — Zombie, 3/3
//!
//! This creature has flying as long as you control a Dragon.
//! When a Dragon enters, you may return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread e960472e348f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladewingsThrall
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Dragon),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Dragon)),
                )
            },
        )
        .in_graveyard()
        .effect(&may(you(), &return_to_battlefield(this()))),
    ])
    .card();
