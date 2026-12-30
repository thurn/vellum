// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Dark-Dwellers {3}{R}{R}
//! Creature — Goblin, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, you may cast target instant or sorcery card with mana value 3 or less
//! from your graveyard without paying its mana cost. If that spell would be put into your
//! graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinDarkDwellers
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&may_cast_on(
            you(),
            target(),
            &const {
                CastTerms::FREE.exiled_instead().spells(
                    const {
                        &Filter::All(&[
                            Filter::AnyOf(&[
                                Filter::Types(Types::INSTANT),
                                Filter::Types(Types::SORCERY),
                            ]),
                            mana_value_at_most(3),
                        ])
                    },
                )
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DWELLERS: &str = Card::GoblinDarkDwellers;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Goblin Dark-Dwellers casts an instant from your graveyard and exiles it",
            )
            .interaction(&[BOLT])
            .hand(P0, &[DWELLERS])
            .battlefield(P0, &[Card::Mountain; 5])
            .graveyard(P0, &[BOLT])
            .actions(&[
                ME.casts(DWELLERS),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.has(Zone::Exile, BOLT, 1),
            ]),
        ];
}
