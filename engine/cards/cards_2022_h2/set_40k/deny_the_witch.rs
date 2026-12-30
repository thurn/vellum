// Generated from the card store by `just card header`: notes go below the end marker.
//! Deny the Witch {1}{W}{U}{B}
//! Instant
//!
//! Counter target spell, activated ability, or triggered ability. Its controller loses life equal
//! to the number of creatures you control.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenyTheWitch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell_or_ability())
        .effect(&sequence(&[
            counter(target()),
            Effect::LoseLife {
                player: controller_of(target()),
                amount: Amount::Count(&permanents_controlled_by(
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent's Strip Mine ability is countered. They, not the caster, lose 2 life for
        // the caster's two creatures, and the targeted Plains stays.
        Scenario::new("Deny the Witch counters an ability and its controller loses life")
            .interaction(&[Card::StripMine])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Plains,
                    Card::Swamp,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[Card::DenyTheWitch])
            .battlefield(P1, &[Card::StripMine])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Plains),
                ME.casts(Card::DenyTheWitch),
                stack(0),
                ME.controls(Card::Plains, 1),
                THEM.life(18),
                ME.life(20),
            ]),
    ];
}
