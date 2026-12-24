// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrotic Wound {B}
//! Instant
//!
//! Undergrowth — Target creature gets -X/-X until end of turn, where X is the number of creature
//! cards in your graveyard. If that creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (unread 04d12f1f8ec5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecroticWound
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::minus_pt_by(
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
            ),
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Undergrowth")])
    .card();
