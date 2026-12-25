// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowfax, Lord of Horses {3}{R}{W}
//! Legendary Creature — Horse, 4/4
//!
//! Horses you control have haste. (They can attack and {T} as soon as they come under your
//! control.)
//! Whenever Shadowfax attacks, you may put a creature card with lesser power from your hand onto
//! the battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto};

pub static CARD: CardDef = Printed::ShadowfaxLordOfHorses
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[yours(), Filter::Subtype(Subtype::Horse)])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        whenever_attacks(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &Players::You,
                    Filter::All(&[
                        creature(),
                        Filter::stat(
                            Stat::Power,
                            Comparison::LessThan,
                            StatValue::Amount(&Amount::Power(Objects::This)),
                        ),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                ..onto_battlefield(those())
            }),
        ])),
    ])
    .card();
