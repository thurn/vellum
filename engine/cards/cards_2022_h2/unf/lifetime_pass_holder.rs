// Generated from the card store by `just card header`: notes go below the end marker.
//! "Lifetime" Pass Holder {B}
//! Creature — Zombie Guest, 2/1
//!
//! This creature enters tapped.
//! When this creature dies, open an Attraction.
//! Whenever you roll to visit your Attractions, if you roll a 6, you may return this card from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifetimePassHolder
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::DIES).effect(&open_attractions(you(), 1)),
        Ability::triggered(&Trigger::rolls_to_visit(Players::You))
            .only_if(&Condition::Compare(
                Amount::Carried,
                Comparison::Equal,
                Amount::Fixed(6),
            ))
            .in_graveyard()
            .effect(&may(you(), &return_to_battlefield(this()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOLDER: &str = Card::LifetimePassHolder;
    const CUTTER: &str = Card::LineCutter;
    const DIE: &str = Card::SixSidedDie;
    const MURDER: &str = Card::Murder;
    const BOOTH: &str = Card::InformationBooth;

    /// The Holder is in P0's graveyard and Line Cutter, which rolls to visit, is in hand.
    const BURIED: Scenario = Scenario::setup()
        .interaction(&[CUTTER])
        .graveyard(P0, &[HOLDER])
        .battlefield(P0, &[Card::Swamp; 4])
        .hand(P0, &[CUTTER]);

    pub const SCENARIOS: &[Scenario] = &[
        BURIED
            .titled("a roll to visit of 6 may return the Holder, tapped")
            .rolls(&[6])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(HOLDER, 1),
                ME.tapped(HOLDER, 1),
            ]),
        BURIED
            .titled("a roll to visit of 5 leaves the Holder in the graveyard")
            .rolls(&[5])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, HOLDER, 1),
            ]),
        Scenario::new("a 6 on a die that visits nothing leaves the Holder in the graveyard")
            .interaction(&[DIE])
            .rolls(&[6])
            .graveyard(P0, &[HOLDER])
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[DIE])
            .actions(&[
                ME.casts(DIE),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, HOLDER, 1),
            ]),
        Scenario::new("the Holder opens an Attraction as it dies")
            .interaction(&[MURDER, BOOTH])
            .attractions(P0, &[vellum_card::AttractionPrint(49)])
            .battlefield(P0, &[HOLDER, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[MURDER])
            .actions(&[ME.casts(MURDER), Resolve, Resolve, ME.controls(BOOTH, 1)]),
    ];
}
