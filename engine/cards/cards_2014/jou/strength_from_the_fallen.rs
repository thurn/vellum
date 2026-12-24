// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength from the Fallen {1}{G}
//! Enchantment
//!
//! Constellation — Whenever this enchantment or another enchantment you control enters, target
//! creature gets +X/+X until end of turn, where X is the number of creature cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread 48b18435da0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::StrengthFromTheFallen
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            )],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
