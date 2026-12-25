// Generated from the card store by `just card header`: notes go below the end marker.
//! The World Tree
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! As long as you control six or more lands, lands you control have "{T}: Add one mana of any
//! color."
//! {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice this land: Search your library for any number of
//! God cards, put them onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 38659f2647c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWorldTree
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(6),
            )),
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of(
            mana("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::God),
            count: Amount::Fixed(u8::MAX),
            found: Found::OntoBattlefield,
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
