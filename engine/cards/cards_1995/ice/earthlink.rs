// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthlink {3}{B}{R}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {2}.
//! Whenever a creature dies, that creature's controller sacrifices a land of their choice.
// End of the generated card header.
// Provisional (unread e0d3a6db3319, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Earthlink
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{2}"))),
            Ability::triggered(
                &const {
                    Trigger::of(
                        vellum_card::TriggerEvent::Dies,
                        vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                    )
                },
            )
            .effect(&sacrifice_chosen(
                controller_of(that_card()),
                Filter::Types(Types::LAND),
                1,
            )),
        ])
        .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
        .card();
