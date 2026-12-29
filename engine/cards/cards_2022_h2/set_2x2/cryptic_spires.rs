// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptic Spires
//! Land
//!
//! As you create your deck, circle two of the colors below.
//! This land enters tapped.
//! {T}: Add one mana of either of the circled colors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrypticSpires
    .abilities(&[
        Ability::deck_colors(2),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &[Term::deck_colors(1)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIRES: &str = Card::CrypticSpires;
    /// How a decklist writes the card with white and blue circled, and with black and green.
    const WHITE_BLUE: &str = "Cryptic Spires [WU]";
    const BLACK_GREEN: &str = "Cryptic Spires [BG]";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It enters tapped and makes a circled color a turn later")
            .hand(P0, &[WHITE_BLUE, Prop::GreenWhiteCreature])
            .battlefield(P0, &[Card::Forest])
            .actions(&[
                ME.plays(SPIRES),
                ME.tapped(SPIRES, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(SPIRES, 0),
                ME.casts(Prop::GreenWhiteCreature),
                ME.tapped(SPIRES, 1),
                Resolve,
                ME.controls(Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Two circled alike pay for two blue mana")
            .battlefield(P0, &[WHITE_BLUE, WHITE_BLUE])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[Prop::GreenCreature])
            .hand(P0, &[Prop::Instant])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Prop::GreenCreature),
                ME.casts(Prop::Instant),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        // "You can choose the same two colors for each of them, or you can make different choices
        // for different cards."
        Scenario::new("Two circled differently each pay their own color")
            .battlefield(P0, &[BLACK_GREEN, WHITE_BLUE])
            .hand(P0, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Prop::GreenWhiteCreature),
                ME.tapped(SPIRES, 2),
                Resolve,
                ME.controls(Prop::GreenWhiteCreature, 1),
            ]),
        // "They do not make Cryptic Spires those colors. It is still colorless."
        Scenario::new("The circled colors do not color the land")
            .battlefield(P0, &[WHITE_BLUE])
            .actions(&[ME.colored(Zone::Battlefield, SPIRES, Colors::NONE)]),
        // Death Ward needs {W}. The Ornithopter, which is free, is all that can be cast.
        Scenario::new("It makes no color that was not circled")
            .battlefield(P0, &[BLACK_GREEN])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Prop::Regeneration, Prop::ColorlessCreature])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
