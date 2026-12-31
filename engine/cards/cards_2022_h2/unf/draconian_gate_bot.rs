// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconian Gate-Bot {5}
//! Artifact Creature — Robot, 4/2
//!
//! When this creature enters, choose one —
//! • Open an Attraction. (Put the top card of your Attraction deck onto the battlefield.)
//! • Destroy target Attraction. (It's put into its owner's junkyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&open_attractions(you(), 1), &[]),
    Mode::new(
        &destroy(target()),
        &[TargetSpec::permanent(Filter::Subtype(Subtype::Attraction))],
    ),
]);

pub static CARD: CardDef = Printed::DraconianGateBot
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::AttractionPrint;

    const BOOTH: &str = Card::InformationBooth;
    const PRINT: AttractionPrint = AttractionPrint(49);
    const BOT: &str = Card::DraconianGateBot;
    const WASTES: &[&str] = &[Card::Swamp; 5];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Draconian Gate-Bot destroys an Attraction into its owner's junkyard")
            .interaction(&[BOOTH])
            .battlefield(P0, WASTES)
            .battlefield(P1, &[BOOTH])
            .hand(P0, &[BOT])
            .actions(&[
                ME.casts(BOT),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                THEM.has(Zone::Command, BOOTH, 1),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        Scenario::new("Draconian Gate-Bot opens an Attraction")
            .interaction(&[BOOTH])
            .attractions(P0, &[PRINT])
            .battlefield(P0, WASTES)
            .hand(P0, &[BOT])
            .actions(&[
                ME.casts(BOT),
                Resolve,
                Resolve,
                ME.controls(BOOTH, 1),
            ]),
    ];
}
