// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Somnophage {1}{B}
//! Creature — Nightmare, */*
//!
//! Cruel Somnophage's power and toughness are each equal to the number of creature cards in all
//! graveyards.
//!
//! Can't Wake Up {1}{U}
//! Sorcery — Adventure
//!
//! Target player mills four cards. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARDS: Objects = Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Types(Types::CREATURE),
};

pub static CARD: CardDef = card_with_shape(
    Card::CruelSomnophage,
    PrintedShape::CruelSomnophage,
    &[
        Printed::CruelSomnophage.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&CREATURE_CARDS),
                &Amount::Count(&CREATURE_CARDS),
            )],
        })]),
        Printed::CantWakeUp.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NIGHTMARE: &str = Card::CruelSomnophage;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature cards of both graveyards count, and a creature that dies adds one.
        Scenario::new("Cruel Somnophage counts the creature cards in all graveyards")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[NIGHTMARE, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P0, &[Prop::Vanilla])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[
                ME.pt(NIGHTMARE, 2, 2),
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.pt(NIGHTMARE, 3, 3),
            ]),
        // The four milled creature cards count once the creature is cast from exile.
        Scenario::new("Can't Wake Up mills four and Cruel Somnophage is then cast from exile")
            .hand(P0, &[NIGHTMARE])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp, Card::Swamp])
            .library(P0, &[Prop::Vanilla; 4])
            .actions(&[
                ME.casts_face(NIGHTMARE, FaceIx::BACK),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 4),
                ME.has(Zone::Exile, NIGHTMARE, 1),
                ME.casts(NIGHTMARE),
                Resolve,
                ME.pt(NIGHTMARE, 4, 4),
            ]),
    ];
}
