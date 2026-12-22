// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathartic Parting {1}{G}
//! Sorcery
//!
//! The owner of target artifact or enchantment an opponent controls shuffles it into their library.
//! You may shuffle up to four target cards from your graveyard into your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharticParting
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                Filter::Whose(&Players::EachOpponent),
            ])),
            TargetSpec::up_to(4, TargetKind::GraveyardCard, yours()),
        ])
        .effect(&sequence(&[
            shuffle_into(owner_of(nth_target(0)), nth_target(0)),
            may(you(), &shuffle_into(you(), nth_target(1))),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARTING: &str = Card::CatharticParting;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cathartic Parting shuffles an artifact and a graveyard card away")
            .hand(P0, &[PARTING])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .graveyard(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                ME.casts(PARTING),
                ME.target_count(1),
                Resolve,
                ME.yes(),
                THEM.controls(Prop::Artifact, 0),
                THEM.has(Zone::Graveyard, Prop::Artifact, 0),
                ME.has(Zone::Library, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, PARTING, 1),
            ]),
        Scenario::new("Declining leaves the targeted graveyard card where it is")
            .hand(P0, &[PARTING])
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .graveyard(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                ME.casts(PARTING),
                ME.target_count(1),
                Resolve,
                ME.no(),
                THEM.controls(Prop::Artifact, 0),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
