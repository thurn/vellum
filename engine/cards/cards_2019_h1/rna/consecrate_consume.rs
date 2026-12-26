// Generated from the card store by `just card header`: notes go below the end marker.
//! Consecrate {1}{W/B}
//! Instant
//!
//! Exile target card from a graveyard.
//! Draw a card.
//!
//! Consume {2}{W}{B}
//! Sorcery
//!
//! Target player sacrifices a creature with the greatest power among creatures they control. You
//! gain life equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ConsecrateConsume,
    PrintedShape::Consecrate,
    &[
        Printed::Consecrate.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[exile(target()), draw(you(), 1)]))]),
        Printed::Consume.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                sacrifice_chosen(
                    target_player(),
                    Filter::All(&[
                        creature(),
                        Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                    ]),
                    1,
                ),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Power(Objects::Sacrificed),
                },
            ]))]),
    ],
);
