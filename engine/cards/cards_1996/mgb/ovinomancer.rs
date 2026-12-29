// Generated from the card store by `just card header`: notes go below the end marker.
//! Ovinomancer {2}{U}
//! Creature — Human Wizard, 0/1
//!
//! When this creature enters, sacrifice it unless you return three basic lands you control to their
//! owner's hand.
//! {T}, Return this creature to its owner's hand: Destroy target creature. It can't be regenerated.
//! That creature's controller creates a 0/1 green Sheep creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ovinomancer
static SHEEP: CardDef = Token::SheepToken.card();

pub static CARD: CardDef = Printed::Ovinomancer
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::return_n_to_hand(
                    Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
                    3,
                )]),
            ),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::RETURN_THIS]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy_without_regeneration(target()),
                create_tokens(controller_of(nth_target(0)), &SHEEP, 1),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[
            (1, Reference::It),
            (2, Reference::It),
            (3, Reference::That(ReferenceNoun::Creature)),
        ]),
    ])
    .card()
    .creating(&[&SHEEP]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OVINOMANCER: &str = Card::Ovinomancer;
    const SHEEP: &str = "Sheep Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("returning three basic lands together keeps it")
            .hand(P0, &[OVINOMANCER])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Plains,
                    Card::Swamp,
                    Card::Forest,
                    Prop::NonbasicLand,
                ],
            )
            .actions(&[
                ME.casts(OVINOMANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(Card::Plains),
                ME.picks_up_to(Card::Swamp),
                ME.controls(OVINOMANCER, 1),
                ME.has_cards(Zone::Hand, 3),
                ME.controls(Card::Forest, 1),
                ME.controls(Prop::NonbasicLand, 1),
            ]),
        Scenario::new("with only two basic lands it is sacrificed and no land returns")
            .hand(P0, &[OVINOMANCER])
            .battlefield(P0, &[Card::Island, Card::Plains, Prop::NonbasicLand])
            .actions(&[
                ME.casts(OVINOMANCER),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, OVINOMANCER, 1),
                ME.has_cards(Zone::Hand, 0),
                ME.controls(Card::Island, 1),
                ME.controls(Card::Plains, 1),
            ]),
        Scenario::new("the controller of an indestructible target still gets the Sheep")
            .interaction(&[Card::DarksteelColossus])
            .battlefield(P0, &[OVINOMANCER])
            .battlefield(P1, &[Card::DarksteelColossus])
            .actions(&[
                ME.activates(OVINOMANCER, 1),
                ME.targets(Card::DarksteelColossus),
                ME.has(Zone::Hand, OVINOMANCER, 1),
                Resolve,
                THEM.controls(Card::DarksteelColossus, 1),
                THEM.controls(SHEEP, 1),
                ME.controls(SHEEP, 0),
            ]),
        Scenario::new("targeting itself, it returns to pay the cost and nobody gets a Sheep")
            .battlefield(P0, &[OVINOMANCER])
            .actions(&[
                ME.activates(OVINOMANCER, 1),
                Resolve,
                ME.has(Zone::Hand, OVINOMANCER, 1),
                ME.controls(SHEEP, 0),
            ]),
    ];
}
