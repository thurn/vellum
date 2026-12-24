// Generated from the card store by `just card header`: notes go below the end marker.
//! Daretti, Rocketeer Engineer {4}{R}
//! Legendary Creature — Goblin Artificer, */5
//!
//! Daretti's power is equal to the greatest mana value among artifacts you control.
//! Whenever Daretti enters or attacks, choose target artifact card in your graveyard. You may
//! sacrifice an artifact. If you do, return the chosen card to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static REBUILD: Effect = sequence(&[
    may(
        you(),
        &sacrifice_chosen(Players::You, Filter::Types(Types::ARTIFACT), 1),
    ),
    if_then(if_you_do(), &return_to_battlefield(target())),
]);

const ARTIFACT_CARD: TargetSpec = TargetSpec::one(
    TargetKind::GraveyardCard,
    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
);

pub static CARD: CardDef = Printed::DarettiRocketeerEngineer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Greatest(
                Stat::ManaValue,
                &permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ])),
            ))],
        }),
        when_enters(&REBUILD).target(&ARTIFACT_CARD),
        whenever_attacks(&REBUILD)
            .target(&ARTIFACT_CARD)
            .in_paragraph_before(),
    ])
    .card();
