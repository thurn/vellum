// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Salvation {2}{W}{W}
//! Instant
//!
//! Choose up to three target permanent cards in graveyards that were put there from the battlefield
//! this turn. Return them to the battlefield tapped under their owners' control. You draw a card
//! for each opponent who controls one or more of those permanents.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Permanent cards in graveyards that were put there from the battlefield this turn".
const FALLEN: Filter = Filter::All(&[
    Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Battlefield),
    },
    Filter::Types(Types::PERMANENT),
]);

/// Whether the player asked about controls one or more of the returned permanents.
const CONTROLS_ONE: Condition = exists(&permanents(Filter::All(&[
    Filter::OneOf(&Objects::Those),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::SuddenSalvation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(3, TargetKind::GraveyardCard, FALLEN))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(target())
            }),
            Effect::Draw {
                player: you(),
                count: Amount::PlayersWho(Players::EachOpponent, &CONTROLS_ONE),
            },
        ]))])
    .card();
