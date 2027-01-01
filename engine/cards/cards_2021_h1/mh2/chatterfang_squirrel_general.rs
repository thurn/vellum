// Generated from the card store by `just card header`: notes go below the end marker.
//! Chatterfang, Squirrel General {2}{G}
//! Legendary Creature — Squirrel Warrior, 3/3
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! If one or more tokens would be created under your control, those tokens plus that many 1/1 green
//! Squirrel creature tokens are created instead.
//! {B}, Sacrifice X Squirrels: Target creature gets +X/-X until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PtSigns;

static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::ChatterfangSquirrelGeneral
    .keywords(Keywords::FORESTWALK)
    .abilities(&[
        Ability::replacing(&Replacement::plus_token_each(Players::You, &SQUIRREL)),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_x(Filter::Subtype(Subtype::Squirrel))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::pt_by(
                &Amount::X,
                &Amount::X,
                PtSigns::PlusMinus,
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHATTERFANG: &str = Card::ChatterfangSquirrelGeneral;
    const CHATTER: &str = Card::ChatterOfTheSquirrel;
    const ALTAR: &str = Card::PhyrexianAltar;

    pub const SCENARIOS: &[Scenario] = &[
        // One Squirrel token would be created, so one more is, and X may then be 2.
        Scenario::new("Chatterfang adds a Squirrel and gives +X/-X for the two sacrificed")
            .interaction(&[CHATTER])
            .battlefield(P0, &[CHATTERFANG, Card::Forest, Card::Swamp])
            .hand(P0, &[CHATTER])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(CHATTER),
                Resolve,
                ME.controls("Squirrel Token", 2),
                ME.activates(CHATTERFANG, 1),
                ME.x(2),
                ME.targets(Prop::GreenCreature),
                ME.picks("Squirrel Token"),
                ME.picks("Squirrel Token"),
                Resolve,
                ME.controls("Squirrel Token", 0),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        // Only the Altar makes black here, so one of the three Squirrels pays {B} and X is at
        // most 2 (CR 118.3).
        Scenario::new("Chatterfang keeps the Squirrels X counts from Phyrexian Altar")
            .interaction(&[CHATTER, ALTAR])
            .battlefield(P0, &[CHATTERFANG, ALTAR, Card::Forest])
            .hand(P0, &[CHATTER])
            .actions(&[
                ME.casts(CHATTER),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Resolve,
                ME.activates(CHATTERFANG, 1),
                ME.deciding(DecisionKind::X, 3),
            ]),
        // One of the twelve tokens pays {B} at the Altar, which leaves eleven and Chatterfang, a
        // Squirrel too (CR 118.3).
        Scenario::new("Chatterfang counts many Squirrels beside Phyrexian Altar")
            .interaction(&[ALTAR])
            .battlefield(P0, &[CHATTERFANG, ALTAR, Card::Forest])
            .permanents(P0, &[Permanent::token("Squirrel Token"); 12])
            .actions(&[
                ME.activates(CHATTERFANG, 1),
                ME.deciding(DecisionKind::X, 13),
            ]),
    ];
}
