// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Substitution {2}{U}{U}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Exchange control of target noncreature spell and target creature. Then the spell's controller
//! may choose new targets for it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenSubstitution
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Spell,
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ),
                TargetSpec::creature(),
            ])
            .effect(&sequence(&[
                exchange_control(target(), nth_target(1)),
                Effect::OnStack(StackEffect::ChangeTargets {
                    of: target(),
                    how: TargetChange::ChooseNewBy(Players::ControllerOf(target())),
                }),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUBSTITUTION: &str = Card::SuddenSubstitution;

    pub const SCENARIOS: &[Scenario] = &[
        // The sorcery is exchanged, and its new controller turns it on the creature of the
        // player who cast it.
        Scenario::new("The new controller of the exchanged spell chooses its target")
            .hand(P0, &[SUBSTITUTION])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P1, &[Prop::Sorcery])
            .battlefield(P1, &[Card::Plains, Prop::GreenCreature])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Prop::Sorcery),
                THEM.targets(Prop::Vanilla),
                ME.casts(SUBSTITUTION),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.targets(Prop::GreenCreature),
                ME.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Vanilla, 1),
                Resolve,
                ME.has(Zone::Library, Prop::GreenCreature, 0),
                THEM.has(Zone::Library, Prop::GreenCreature, 1),
            ]),
    ];
}
