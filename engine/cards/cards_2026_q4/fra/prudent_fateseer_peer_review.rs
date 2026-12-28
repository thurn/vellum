// Generated from the card store by `just card header`: notes go below the end marker.
//! Prudent Fateseer {1}{W/U}{W/U}
//! Creature — Dwarf Wizard, 1/4
//!
//! This creature enters prepared.
//! Whenever you scry or surveil, creatures you control get +1/+0 until end of turn. This ability
//! triggers only once each turn.
//!
//! Peer Review {2}{W/U}
//! Sorcery
//!
//! Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = card_with_shape(
    Card::PrudentFateseerPeerReview,
    PrintedShape::PrudentFateseer,
    &[
        Printed::PrudentFateseer.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::triggered(&Trigger::scries_or_surveils(Players::You))
                .triggers_once_each_turn()
                .effect(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                )),
        ]),
        Printed::PeerReview.abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &CADET, 1),
            surveil(you(), 1),
        ]))]),
    ],
)
.creating(&[&CADET]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::PrudentFateseerPeerReview;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Peer Review makes a Cadet that Prudent Fateseer pumps on surveil")
                .hand(P0, &[CARD_NAME])
                .battlefield(P0, &[Card::Island; 6])
                .actions(&[
                    ME.casts("Prudent Fateseer"),
                    Resolve,
                    ME.casts_face("Peer Review", FaceIx::BACK),
                    Resolve,
                    ME.done_picking(),
                    Resolve,
                    ME.token_pt("Cadet", 3, 2),
                    ME.pt("Prudent Fateseer", 2, 4),
                ]),
        ];
}
