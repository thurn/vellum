// Generated from the card store by `just card header`: notes go below the end marker.
//! Verrak, Warped Sengir {1}{W}{B}
//! Legendary Creature — Vampire, 2/2
//!
//! Flying, deathtouch, lifelink
//! Whenever you activate an ability that isn't a mana ability, if life was paid to activate it, you
//! may pay that much life again. If you do, copy that ability. You may choose new targets for the
//! copy.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That much life": the life paid to activate the ability Verrak triggered on.
const LIFE_PAID: Amount = Amount::Paid(PaidAmount::LifePaidToActivate(Objects::TriggeredOn));

pub static CARD: CardDef = Printed::VerrakWarpedSengir
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::triggered(&Trigger::activates(Players::You))
        .only_if(&Condition::Compare(
            LIFE_PAID,
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::LifeFor(&LIFE_PAID)])),
            if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Verrak copies Arguel's Blood Fast when its life payment is paid again")
                .interaction(&[Card::ArguelsBloodFast])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::VerrakWarpedSengir,
                        Card::ArguelsBloodFast,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
                    }),
                    Action::activate(P0, Card::ArguelsBloodFast, 0),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 16,
                    }),
                ]),
        ];
}
