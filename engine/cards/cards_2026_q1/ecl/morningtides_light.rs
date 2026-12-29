// Generated from the card store by `just card header`: notes go below the end marker.
//! Morningtide's Light {3}{W}
//! Sorcery
//!
//! Exile any number of target creatures. At the beginning of the next end step, return those cards
//! to the battlefield tapped under their owners' control.
//! Until your next turn, prevent all damage that would be dealt to you.
//! Exile Morningtide's Light.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorningtidesLight
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                exile_linked(target()),
                delay_with(1, those()),
                prevent_all_damage_until_your_next_turn(
                    Recipients::Players(you()),
                    PreventSide::To,
                ),
                exile(this()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
