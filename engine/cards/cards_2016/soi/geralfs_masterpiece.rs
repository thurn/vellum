// Generated from the card store by `just card header`: notes go below the end marker.
//! Geralf's Masterpiece {3}{U}{U}
//! Creature — Zombie Horror, 7/7
//!
//! Flying
//! This creature gets -1/-1 for each card in your hand.
//! {3}{U}, Discard three cards: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeralfsMasterpiece
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                PtSigns::Minus,
            )],
        }),
        Ability::activated(Cost::of(
            mana("{3}{U}"),
            &[CostPart::Chosen(
                vellum_card::CostAction::Discard,
                vellum_card::Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: vellum_card::Measure::Count(3),
                },
            )],
        ))
        .in_graveyard()
        .effect(&put_onto_battlefield(&vellum_card::PutOnto {
            objects: Objects::This,
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
