// Generated from the card store by `just card header`: notes go below the end marker.
//! Chupacabra Echo {2}{B}{B}
//! Creature — Beast Horror Spirit, 3/2
//!
//! Fathomless descent — When this creature enters, target creature an opponent controls gets -X/-X
//! until end of turn, where X is the number of permanent cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChupacabraEcho
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
            )],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Fathomless descent")])
    .card();
