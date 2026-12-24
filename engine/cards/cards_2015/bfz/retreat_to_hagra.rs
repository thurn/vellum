// Generated from the card store by `just card header`: notes go below the end marker.
//! Retreat to Hagra {2}{B}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, choose one —
//! • Target creature gets +1/+0 and gains deathtouch until end of turn.
//! • Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 7fbb27d78407, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RetreatToHagra
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::DEATHTOUCH),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &sequence(&[lose_life(each_opponent(), 1), gain_life(you(), 1)]),
                &[],
            ),
        ]))
        .landfall()])
    .card();
