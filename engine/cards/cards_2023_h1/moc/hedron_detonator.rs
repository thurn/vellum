// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedron Detonator {2}{R}
//! Creature — Goblin Artificer, 2/3
//!
//! Whenever an artifact you control enters, this creature deals 1 damage to target opponent.
//! {T}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this
//! turn.
// End of the generated card header.
// Phase draft 0b5480970ab2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HedronDetonator
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 2),
        ]))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
