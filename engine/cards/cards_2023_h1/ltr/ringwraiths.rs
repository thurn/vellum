// Generated from the card store by `just card header`: notes go below the end marker.
//! Ringwraiths {4}{B}{B}
//! Creature — Wraith Knight, 5/5
//!
//! When this creature enters, target creature an opponent controls gets -3/-3 until end of turn. If
//! that creature is legendary, its controller loses 3 life.
//! When the Ring tempts you, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Ringwraiths
    .abilities(&[
        when_enters(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ),
                &lose_life(controller_of(target()), 3),
            ),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        )),
        Ability::triggered(&const { Trigger::ring_tempts(Players::You) })
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
