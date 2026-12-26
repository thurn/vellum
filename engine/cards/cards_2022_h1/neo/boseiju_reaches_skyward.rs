// Generated from the card store by `just card header`: notes go below the end marker.
//! Boseiju Reaches Skyward {3}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Search your library for up to two basic Forest cards, reveal them, put them into your hand,
//! then shuffle.
//! II — Put up to one target land card from your graveyard on top of your library.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Branch of Boseiju
//! Enchantment Creature — Plant, 0/0
//!
//! Reach
//! This creature gets +1/+1 for each land you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = card_with_shape(
    Card::BoseijuReachesSkyward,
    PrintedShape::BoseijuReachesSkyward,
    &[
        Printed::BoseijuReachesSkyward.abilities(&[
            Ability::chapter(1).effect(&Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                count: Amount::Fixed(2),
                found: Found::RevealToHand,
            }),
            Ability::chapter(2)
                .target(&TargetSpec::up_to(
                    1,
                    TargetKind::GraveyardCard,
                    Filter::All(&[land(), Filter::Whose(&Players::You)]),
                ))
                .effect(&put_into_library(target(), LibraryPosition::Top)),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::BranchOfBoseiju
            .keywords(Keywords::REACH)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::plus_pt_by(&LANDS, &LANDS)],
            })]),
    ],
);
