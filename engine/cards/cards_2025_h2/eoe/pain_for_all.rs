// Generated from the card store by `just card header`: notes go below the end marker.
//! Pain for All {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, enchanted creature deals damage equal to its power to any other target.
//! Whenever enchanted creature is dealt damage, it deals that much damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANY_OTHER_TARGET: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::All(&[
        Filter::Types(
            Types::CREATURE
                .union(Types::PLANESWALKER)
                .union(Types::BATTLE),
        ),
        Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
    ]),
);

pub static CARD: CardDef = Printed::PainForAll
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&ANY_OTHER_TARGET)
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: Objects::AttachedTo,
                to: &Recipients::target(vellum_card::SpecIx::new(0)),
                amount: Amount::Power(Objects::AttachedTo),
            })),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::AttachedTo,
            false,
        ))
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: Objects::TriggeredOn,
            to: &Recipients::Players(Players::EachOpponent),
            amount: Amount::Carried,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Pain for All's creature survives Shock and deals that damage to the opponent",
    )
    .interaction(&[Card::HillGiant, Card::Shock])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            Card::HillGiant,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P0, &[Card::PainForAll, Card::Shock])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::PainForAll),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::pass(P0),
        Action::cast(P0, Card::Shock),
        Action::choose(P0, DecisionKind::Target, Card::HillGiant),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::HillGiant,
            count: 1,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 18,
        }),
    ])];
}
