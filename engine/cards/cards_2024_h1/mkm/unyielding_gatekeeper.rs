// Generated from the card store by `just card header`: notes go below the end marker.
//! Unyielding Gatekeeper {1}{W}
//! Creature — Elephant Cleric, 3/2
//!
//! Disguise {1}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature is turned face up, exile another target nonland permanent. If you controlled
//! it, return it to the battlefield tapped. Otherwise, its controller creates a 2/2 white and blue
//! Detective creature token.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnyieldingGatekeeper
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::permanent(nonland()).other())
        .effect(&sequence(&[
            exile(target()),
            if_else(
                Condition::WasControlledBy(those(), &Players::You),
                &put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: Some(Players::You),
                    tapped: true,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
                &create_tokens(its_controller(), &crate::tokens::DETECTIVE, 1),
            ),
        ]))])
    .casting(&[CastingOption::Disguise(Cost::mana(ManaCost::new(
        1,
        [1, 0, 0, 0, 0, 0],
    )))])
    .card()
    .creating(&[&crate::tokens::DETECTIVE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GATEKEEPER: &str = Card::UnyieldingGatekeeper;
    const PLAINS: &str = Card::Plains;
    const MINE: &str = Prop::Vanilla;
    const THEIRS: &str = Prop::GreenCreature;
    const DETECTIVE: &str = crate::tokens::DETECTIVE_TOKEN;
    const TURN_UP: Action = Action::TurnFaceUp {
        player: P0,
        card: GATEKEEPER,
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Unyielding Gatekeeper is cast face down for three mana")
            .hand(P0, &[GATEKEEPER])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
            .actions(&[
                ME.casts_face(GATEKEEPER, FaceIx::DOWN_WARD),
                Resolve,
                ME.face_down(GATEKEEPER, 1),
                ME.pt(GATEKEEPER, 2, 2),
                ME.tapped(PLAINS, 3),
            ]),
        Scenario::new("A disguised Gatekeeper's ward {2} is paid for removal")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(GATEKEEPER).face_down()])
            .hand(P1, &[Prop::Removal])
            .battlefield(P1, &[Card::Island; 5])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.yes(),
                THEM.tapped(Card::Island, 5),
                ME.has(Zone::Hand, GATEKEEPER, 1),
            ]),
        Scenario::new("Turned face up, Gatekeeper blinks its controller's creature tapped")
            .permanents(P0, &[Permanent::new(GATEKEEPER).face_down()])
            .battlefield(P0, &[PLAINS, PLAINS, MINE])
            .actions(&[
                TURN_UP,
                ME.controls(MINE, 1),
                ME.tapped(MINE, 1),
                ME.controls(DETECTIVE, 0),
            ]),
        Scenario::new("Gatekeeper exiles an opponent's permanent and they create a Detective")
            .permanents(P0, &[Permanent::new(GATEKEEPER).face_down()])
            .battlefield(P0, &[PLAINS, PLAINS])
            .battlefield(P1, &[THEIRS])
            .actions(&[
                TURN_UP,
                THEM.controls(THEIRS, 0),
                THEM.has(Zone::Exile, THEIRS, 1),
                THEM.controls(DETECTIVE, 1),
                THEM.token_pt(DETECTIVE, 2, 2),
            ]),
        Scenario::new("An exiled opponent's token does not return and they still get a Detective")
            .permanents(P0, &[Permanent::new(GATEKEEPER).face_down()])
            .battlefield(P0, &[PLAINS, PLAINS])
            .permanents(P1, &[Permanent::token(DETECTIVE)])
            .actions(&[
                TURN_UP,
                THEM.controls(DETECTIVE, 1),
                THEM.token_pt(DETECTIVE, 2, 2),
            ]),
    ];
}
