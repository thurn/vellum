// Generated from the card store by `just card header`: notes go below the end marker.
//! Valakut Exploration {2}{R}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, exile the top card of your library. You may play
//! that card for as long as it remains exiled.
//! At the beginning of your end step, if there are cards exiled with this enchantment, put them
//! into their owner's graveyard, then this enchantment deals that much damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ValakutExploration
    .abilities(&[
        Ability::triggered(&LAND).landfall().effect(&sequence(&[
            exile_linked(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::ExiledWithThis),
                Comparison::MoreThan,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[
                put_into_graveyard(Objects::ExiledWithThis),
                Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Count(&matching(&those(), Filter::InZone(Zone::Graveyard))),
                },
            ])),
    ])
    .card();
