// Generated from the card store by `just card header`: notes go below the end marker.
//! Shu Yun, the Silent Tempest {2}{U}
//! Legendary Creature — Human Monk, 3/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever you cast a noncreature spell, you may pay {R/W}{R/W}. If you do, target creature gains
//! double strike until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShuYunTheSilentTempest
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may_pay(you(), mana("{R/W}{R/W}")),
                if_then(
                    if_you_do(),
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The target is chosen as the ability goes on the stack, before the payment, and
        // prowess is a separate object.
        Scenario::new("The target is chosen before paying, and prowess triggers on its own")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::ShuYunTheSilentTempest,
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                ME.chooses(DecisionKind::TriggerOrder, Card::ShuYunTheSilentTempest),
                ME.targets(Prop::GreenCreature),
                stack(3),
                Resolve,
                ME.yes(),
                ME.tapped(Card::Mountain, 3),
                THEM.life(17),
            ]),
    ];
}
