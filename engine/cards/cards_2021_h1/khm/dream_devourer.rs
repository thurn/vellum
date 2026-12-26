// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Devourer {1}{B}
//! Creature — Demon Cleric, 0/3
//!
//! Each nonland card in your hand without foretell has foretell. Its foretell cost is equal to its
//! mana cost reduced by {2}. (During your turn, you may pay {2} and exile it from your hand face
//! down. Cast it on a later turn for its foretell cost.)
//! Whenever you foretell a card, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamDevourer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Hand),
                Filter::Not(&Filter::HasForetell),
            ])),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::triggered(&Trigger::foretells(Players::You)).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::foretell_for_less()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEVOURER: &str = Card::DreamDevourer;
    /// {3}{W}, with no foretell of its own, so it is given foretell for {1}{W}.
    const GIVEN: &str = Prop::Shielded;

    const fn can_cast_foretold(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Exile,
            card: GIVEN,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "a creature card given foretell is foretold, and cast later for {2} less",
            )
            .hand(P0, &[GIVEN])
            .battlefield(P0, &[DEVOURER, Card::Plains, Card::Plains, Card::Plains])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                ME.activates_given(GIVEN, 0),
                ME.has(Zone::Exile, GIVEN, 1),
                ME.tapped(Card::Plains, 2),
                Resolve,
                ME.pt(DEVOURER, 2, 3),
                can_cast_foretold(false),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.pt(DEVOURER, 0, 3),
                ME.tapped(Card::Plains, 0),
                can_cast_foretold(true),
                Action::Cast {
                    player: P0,
                    card: GIVEN,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_keyed(3),
                },
                Resolve,
                ME.controls(GIVEN, 1),
                ME.has(Zone::Exile, GIVEN, 0),
                ME.tapped(Card::Plains, 2),
            ]),
        ];
}
