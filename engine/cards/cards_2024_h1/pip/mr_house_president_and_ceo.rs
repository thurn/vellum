// Generated from the card store by `just card header`: notes go below the end marker.
//! Mr. House, President and CEO {R}{W}{B}
//! Legendary Artifact Creature — Human, 0/4
//!
//! Whenever you roll a 4 or higher, create a 3/3 colorless Robot artifact creature token. If you
//! rolled 6 or higher, instead create that token and a Treasure token.
//! {4}, {T}: Roll a six-sided die plus an additional six-sided die for each mana from Treasures
//! spent to activate this ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

// Token printings as made by: Mr. House, President and CEO
static ROBOT: CardDef = Token::RobotToken.card();

pub static CARD: CardDef = Printed::MrHousePresidentAndCeo
    .abilities(&[
        Ability::triggered(&Trigger::rolled_at_least(Players::You, 4)).effect(&Effect::If {
            condition: Condition::RolledAtLeast(6),
            then: &create_tokens_together(you(), &[(&ROBOT, 1), (&TREASURE, 1)]),
            otherwise: Some(&create_tokens(you(), &ROBOT, 1)),
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&Effect::roll_dice(
            &Amount::Plus(
                1,
                &Amount::Paid(PaidAmount::ActivationManaFrom(Subtype::Treasure)),
            ),
            6,
            &[],
        )),
    ])
    .card()
    .creating(&[&ROBOT, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOUSE: &str = Card::MrHousePresidentAndCeo;
    const CAMERA: &str = Card::PeterParkersCamera;
    const ROBOT: &str = "Robot Token";
    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mr. House rolls one die when no Treasure pays")
            .rolls(&[6, 6, 6])
            .battlefield(P0, &[HOUSE])
            .permanents(P0, &[Permanent::new(Card::Island); 4])
            .actions(&[
                ME.activates(HOUSE, 1),
                Resolve,
                stack(1),
                Resolve,
                ME.controls(ROBOT, 1),
                ME.controls(TREASURE, 1),
            ]),
        // The Treasures are gone by the time the ability resolves.
        Scenario::new("Mr. House rolls a die more for each Treasure that paid")
            .rolls(&[3, 4, 5])
            .battlefield(P0, &[HOUSE, Card::Island, Card::Island])
            .permanents(P0, &[Permanent::token(TREASURE); 2])
            .actions(&[
                ME.activates(HOUSE, 1),
                ME.controls(TREASURE, 0),
                Resolve,
                Action::order_trigger(P0, HOUSE, 0),
                stack(2),
                Resolve,
                Resolve,
                ME.controls(ROBOT, 2),
                ME.controls(TREASURE, 0),
            ]),
        Scenario::new("Mr. House hears each die that four Treasures paid for")
            .rolls(&[1, 3, 4, 6, 6])
            .battlefield(P0, &[HOUSE])
            .permanents(P0, &[Permanent::token(TREASURE); 4])
            .actions(&[
                ME.activates(HOUSE, 1),
                Resolve,
                Action::order_trigger(P0, HOUSE, 0),
                Action::order_trigger(P0, HOUSE, 0),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(ROBOT, 3),
                ME.controls(TREASURE, 2),
            ]),
        // The copy is put on the stack and not activated, so no mana was spent on it.
        Scenario::new("A copy of Mr. House's ability rolls one die, whatever Treasures paid")
            .interaction(&[CAMERA])
            .rolls(&[4, 1, 6, 6, 6, 6])
            .battlefield(P0, &[HOUSE, Card::Island, Card::Island])
            .permanents(
                P0,
                &[
                    Permanent::new(CAMERA).counters(CounterKind::Film, 1),
                    Permanent::token(TREASURE),
                    Permanent::token(TREASURE),
                    Permanent::token(TREASURE),
                    Permanent::token(TREASURE),
                ],
            )
            .actions(&[
                ME.activates(HOUSE, 1),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 2 }),
                ME.controls(TREASURE, 0),
                ME.activates(CAMERA, 1),
                Resolve,
                stack(2),
                Resolve,
                stack(2),
                Resolve,
                ME.controls(ROBOT, 1),
                Resolve,
                stack(4),
            ]),
    ];
}
