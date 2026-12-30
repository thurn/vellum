// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeleton Crew {3}{B}
//! Creature — Skeleton Pirate, 3/3
//!
//! Each other creature you control that's a Skeleton or Pirate gets +1/+1.
//! Whenever one or more creature cards leave your graveyard, create a 2/2 black Skeleton Pirate
//! creature token. (This ability triggers only from the battlefield.)
//! {5}{B}: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skeleton Crew
use vellum_card::PutOnto;
static SKELETON_PIRATE: CardDef = Token::SkeletonPirateToken.card();

pub static CARD: CardDef =
    Printed::SkeletonCrew
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Skeleton),
                        Filter::Subtype(Subtype::Pirate),
                    ]),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&create_tokens(you(), &SKELETON_PIRATE, 1)),
            Ability::activated(Cost::mana(mana("{5}{B}")))
                .in_graveyard()
                .effect(&put_onto_battlefield(&PutOnto {
                    objects: this(),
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
        .wordings(&[Wording::of(0).says_each()])
        .card()
        .creating(&[&SKELETON_PIRATE]);
