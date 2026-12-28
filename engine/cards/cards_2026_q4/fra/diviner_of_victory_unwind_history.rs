// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner of Victory {U}
//! Creature — Dwarf Wizard, 1/1
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! Whenever you scry or surveil, this creature gets +1/+1 until end of turn.
//!
//! Unwind History {1}{U}
//! Sorcery
//!
//! Return target creature an opponent controls with mana value 3 or less to its owner's hand.
//! Surveil 1.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DivinerOfVictoryUnwindHistory,
    PrintedShape::DivinerOfVictory,
    &[
        Printed::DivinerOfVictory.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::triggered(&Trigger::scries_or_surveils(Players::You)).effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        ]),
        Printed::UnwindHistory.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&sequence(&[return_to_hand(target()), surveil(you(), 1)]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::DivinerOfVictoryUnwindHistory;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Unwind History returns a creature and its surveil grows Diviner of Victory",
    )
    .hand(P0, &[CARD_NAME])
    .battlefield(P0, &[Card::Island; 3])
    .battlefield(P1, &[Prop::Vanilla])
    .actions(&[
        ME.casts("Diviner of Victory"),
        Resolve,
        ME.casts_face("Unwind History", FaceIx::BACK),
        Resolve,
        ME.done_picking(),
        Resolve,
        THEM.has(Zone::Hand, Prop::Vanilla, 1),
        ME.pt("Diviner of Victory", 2, 2),
    ])];
}
