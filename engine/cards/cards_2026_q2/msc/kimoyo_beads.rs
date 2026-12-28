// Generated from the card store by `just card header`: notes go below the end marker.
//! Kimoyo Beads {4}
//! Artifact
//!
//! At the beginning of your end step, choose one that hasn't been chosen —
//! • AV Bead — Draw a card.
//! • Communication Bead — Create two 1/1 white Soldier creature tokens.
//! • Prime Bead — You gain 3 life. Exile this artifact, then return it to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static SOLDIER: CardDef = Token::SoldierToken.card();

static BEADS: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN,
    &[
        Mode::new(&draw(you(), 1), &[]),
        Mode::new(&create_tokens(you(), &SOLDIER, 2), &[]),
        Mode::new(
            &sequence(&[
                gain_life(you(), 3),
                exile(this()),
                put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ]),
            &[],
        ),
    ],
);

pub static CARD: CardDef = Printed::KimoyoBeads
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).choosing(&BEADS)])
    .card()
    .creating(&[&SOLDIER]);
