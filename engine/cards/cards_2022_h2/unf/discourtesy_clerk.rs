// Generated from the card store by `just card header`: notes go below the end marker.
//! Discourtesy Clerk {3}{B}
//! Creature — Vampire Employee, 3/2
//!
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
//! At the beginning of your end step, if you control three or more Attractions, you draw a card and
//! you lose 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscourtesyClerk
    .abilities(&[
        when_enters(&open_attractions(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Attraction),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOOTH: &str = Card::InformationBooth;
    const CLERK: &str = Card::DiscourtesyClerk;
    const SHATTER: &str = Card::Shatter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Discourtesy Clerk draws and loses life with three Attractions")
            .interaction(&[BOOTH])
            .battlefield(P0, &[CLERK, BOOTH, BOOTH, BOOTH])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .actions(&[
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(19),
            ]),
        Scenario::new("Discourtesy Clerk does nothing once one of three Attractions is destroyed")
            .interaction(&[SHATTER, BOOTH])
            .battlefield(
                P0,
                &[CLERK, BOOTH, BOOTH, BOOTH, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[SHATTER])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(SHATTER),
                Resolve,
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                stack(0),
                ME.life(20),
            ]),
    ];
}
