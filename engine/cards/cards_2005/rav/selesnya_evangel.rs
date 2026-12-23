// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Evangel {G}{W}
//! Creature — Elf Shaman, 1/2
//!
//! {1}, {T}, Tap an untapped creature you control: Create a 1/1 green Saproling creature token.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Selesnya Evangel
use vellum_card::cost::{Chosen, Measure};
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SelesnyaEvangel
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ],
    ))
    .effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVANGEL: &str = Card::SelesnyaEvangel;
    const SAPROLINGS: &str = "Saproling Token";

    pub const SCENARIOS: &[Scenario] = &[
        // CR 601.2g: Llanowar Elves is the only mana for the {1}, so the creature to tap is
        // the other one, and there is nothing to choose.
        Scenario::new("Selesnya Evangel taps the creature that isn't needed for mana")
            .interaction(&[Card::LlanowarElves])
            .battlefield(P0, &[EVANGEL, Card::LlanowarElves, Prop::Vanilla])
            .actions(&[
                ME.activates(EVANGEL, 0),
                Resolve,
                ME.tapped(Card::LlanowarElves, 1),
                ME.tapped(Prop::Vanilla, 1),
                ME.controls(SAPROLINGS, 1),
            ]),
        Scenario::new("Selesnya Evangel's only other creature can't both pay and be tapped")
            .interaction(&[Card::LlanowarElves])
            .battlefield(P0, &[EVANGEL, Card::LlanowarElves])
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(EVANGEL, false)]),
    ];
}
