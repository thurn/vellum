// Generated from the card store by `just card header`: notes go below the end marker.
//! Chorale of the Void {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Whenever enchanted creature attacks, put target creature card from defending player's graveyard
//! onto the battlefield under your control tapped and attacking.
//! Void — At the beginning of your end step, sacrifice this Aura unless a nonland permanent left
//! the battlefield this turn or a spell was warped this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::ChoraleOfTheVoid
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&ENCHANTED_ATTACKS)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::DefendingPlayer),
            ])))
            .effect(&put_onto_battlefield(&PutOnto {
                tapped: true,
                attacking: Arrival::attacking(Players::EachOpponent).attacking,
                ..onto_battlefield_under(target(), you())
            })),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_then(
            Condition::Not(&Condition::VOID),
            &sacrifice(this()),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
