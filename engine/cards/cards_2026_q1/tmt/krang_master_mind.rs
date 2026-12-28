// Generated from the card store by `just card header`: notes go below the end marker.
//! Krang, Master Mind {6}{U}{U}
//! Legendary Artifact Creature — Utrom Warrior, 1/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! When Krang enters, if you have fewer than four cards in hand, draw cards equal to the
//! difference.
//! Krang gets +1/+0 for each other artifact you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const HAND: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::You,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::KrangMasterMind
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Difference(&Amount::Fixed(4), &HAND),
        })
        .only_if(&Condition::Compare(
            HAND,
            Comparison::LessThan,
            Amount::Fixed(4),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ])))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
