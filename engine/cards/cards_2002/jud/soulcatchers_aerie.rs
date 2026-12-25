// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulcatchers' Aerie {1}{W}
//! Enchantment
//!
//! Whenever a Bird is put into your graveyard from the battlefield, put a feather counter on this
//! enchantment.
//! Bird creatures get +1/+1 for each feather counter on this enchantment.
// End of the generated card header.
// Provisional (unread f6e6a7465a4b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulcatchersAerie
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Battlefield),
                    },
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Bird)),
                )
                .whose(Players::You)
            },
        )
        .effect(&add_counters(this(), CounterKind::Feather, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Bird),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Feather),
                &Amount::Counters(Objects::This, CounterKind::Feather),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
