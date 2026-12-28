// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarpadian Empires, Vol. VII {3}
//! Artifact — Book
//!
//! As this artifact enters, choose white Citizen, blue Camarid, black Thrull, red Goblin, or green
//! Saproling.
//! {3}, {T}: Create a 1/1 creature token of the chosen color and type.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CITIZEN: CardDef = Token::CitizenToken.card();
static CAMARID: CardDef = Token::CamaridToken.card();
static THRULL: CardDef = Token::ThrullToken.card();
static GOBLIN: CardDef = Token::GoblinToken.card();
static SAPROLING: CardDef = Token::SaprolingToken.card();

static ACTIVATE: Cost = Cost::of(ManaCost::generic(3), &[CostPart::TAP]);

pub static CARD: CardDef = Printed::SarpadianEmpiresVolVii
    .anchors(&[
        "white Citizen",
        "blue Camarid",
        "black Thrull",
        "red Goblin",
        "green Saproling",
    ])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::activated(ACTIVATE)
            .effect(&create_tokens(you(), &CITIZEN, 1))
            .anchored(0),
        Ability::activated(ACTIVATE)
            .effect(&create_tokens(you(), &CAMARID, 1))
            .anchored(1),
        Ability::activated(ACTIVATE)
            .effect(&create_tokens(you(), &THRULL, 1))
            .anchored(2),
        Ability::activated(ACTIVATE)
            .effect(&create_tokens(you(), &GOBLIN, 1))
            .anchored(3),
        Ability::activated(ACTIVATE)
            .effect(&create_tokens(you(), &SAPROLING, 1))
            .anchored(4),
    ])
    .card()
    .creating(&[&CITIZEN, &CAMARID, &THRULL, &GOBLIN, &SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMPIRES: &str = Card::SarpadianEmpiresVolVii;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Choosing blue Camarid lets Sarpadian Empires create a Camarid token")
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[ISLAND; 6])
                .hand(P0, &[EMPIRES])
                .actions(&[
                    ME.casts(EMPIRES),
                    Resolve,
                    ME.chooses_anchor("blue Camarid"),
                    ME.activates(EMPIRES, 2),
                    Resolve,
                    ME.controls("Camarid Token", 1),
                ]),
        ];
}
