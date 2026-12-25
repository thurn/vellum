// Generated from the card store by `just card header`: notes go below the end marker.
//! Marit Lage's Slumber {1}{U}
//! Legendary Snow Enchantment
//!
//! Whenever Marit Lage's Slumber or another snow permanent you control enters, scry 1.
//! At the beginning of your upkeep, if you control ten or more snow permanents, sacrifice Marit
//! Lage's Slumber. If you do, create Marit Lage, a legendary 20/20 black Avatar creature token with
//! flying and indestructible.
// End of the generated card header.
// Provisional (unread df0c230e29a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Marit Lage's Slumber
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::SNOW),
    ])),
);
static MARIT_LAGE: CardDef = Token::MaritLage
    .keywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE))
    .card();

pub static CARD: CardDef = Printed::MaritLagesSlumber
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&scry(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(10),
            ))
            .effect(&sequence(&[
                sacrifice(this()),
                if_then(Condition::Did, &create_tokens(you(), &MARIT_LAGE, 1)),
            ])),
    ])
    .card()
    .creating(&[&MARIT_LAGE]);
