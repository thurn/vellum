// Generated from the card store by `just card header`: notes go below the end marker.
//! Roving Actuator {3}{R}
//! Artifact Creature — Robot, 3/4
//!
//! Void — When this creature enters, if a nonland permanent left the battlefield this turn or a
//! spell was warped this turn, exile up to one target instant or sorcery card with mana value 2 or
//! less from your graveyard. Copy it. You may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RovingActuator
    .abilities(&[when_enters(&sequence(&[
        exile(target()),
        may_cast_copy_on(
            Players::You,
            those(),
            &const {
                CastTerms::FREE
                    .spells(const { &Filter::All(&[instant_or_sorcery(), mana_value_at_most(2)]) })
            },
        ),
    ]))
    .target(&TargetSpec::up_to_one(
        TargetKind::GraveyardCard,
        Filter::All(&[instant_or_sorcery(), mana_value_at_most(2), yours()]),
    ))
    .only_if(&Condition::VOID)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ACTUATOR: &str = Card::RovingActuator;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Roving Actuator casts a copy of a cheap instant after a permanent left")
                .interaction(&[BOLT])
                .hand(P0, &[BOLT, ACTUATOR])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Prop::Vanilla,
                    ],
                )
                .actions(&[
                    ME.casts(BOLT),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.casts(ACTUATOR),
                    Resolve,
                    ME.target_count(1),
                    Resolve,
                    ME.chooses(DecisionKind::CastOffer, BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    ME.has(Zone::Exile, BOLT, 1),
                ]),
        ];
}
