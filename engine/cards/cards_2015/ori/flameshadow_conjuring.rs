// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameshadow Conjuring {3}{R}
//! Enchantment
//!
//! Whenever a nontoken creature you control enters, you may pay {R}. If you do, create a token
//! that's a copy of that creature. That token gains haste. Exile it at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_OF_YOURS: Filter = Filter::All(&[creature(), yours(), nontoken()]);
const ONE_OF_YOURS_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(NONTOKEN_OF_YOURS),
);

pub static CARD: CardDef = Printed::FlameshadowConjuring
    .abilities(&[
        Ability::triggered(&ONE_OF_YOURS_ENTERS).effect(&sequence(&[
            may_pay(you(), mana("{R}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_copy(you(), Objects::TriggeredOn),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONJURING: &str = Card::FlameshadowConjuring;
    const BEAR: &str = Prop::GreenCreature;
    const SATYR: &str = Card::BoonSatyr;
    const BOARD: &[&str] = &[CONJURING, Card::Forest, Card::Forest, Card::Mountain];

    pub const SCENARIOS: &[Scenario] = &[
        // The token can attack at once, and the next end step exiles it.
        Scenario::new("Flameshadow Conjuring's copy has haste until it is exiled")
            .battlefield(P0, BOARD)
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(BEAR, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(BEAR, 1),
            ]),
        Scenario::new("Declining Flameshadow Conjuring's payment makes no token")
            .battlefield(P0, BOARD)
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                Resolve,
                ME.no(),
                ME.controls(BEAR, 1),
                advance_to(1, TurnStep::End),
                stack(0),
            ]),
        Scenario::new("Flameshadow Conjuring exiles both copies that a doubler makes")
            .interaction(&[Card::AnointedProcession])
            .battlefield(
                P0,
                &[
                    CONJURING,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Card::AnointedProcession,
                ],
            )
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(BEAR, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(BEAR, 1),
            ]),
        Scenario::new("A copy made during the end step lasts until the next one")
            .interaction(&[SATYR])
            .battlefield(
                P0,
                &[
                    CONJURING,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SATYR])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::End),
                ME.casts(SATYR),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(SATYR, 2),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(SATYR, 2),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.controls(SATYR, 1),
            ]),
    ];
}
