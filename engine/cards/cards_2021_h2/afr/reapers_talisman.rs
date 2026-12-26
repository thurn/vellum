// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper's Talisman {B}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, it gains deathtouch until end of turn.
//! Whenever equipped creature attacks alone, defending player loses 2 life and you gain 2 life.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 266fb2c31f5c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapersTalisman
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &const { Trigger::attacks_alone(vellum_card::Subject::AttachedTo, Players::You) },
        )
        .effect(&sequence(&[
            lose_life(defending_player(), 2),
            gain_life(you(), 2),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
