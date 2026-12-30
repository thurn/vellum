// Generated from the card store by `just card header`: notes go below the end marker.
//! Victor Timely, Wily Tycoon {4}{U}
//! Legendary Creature — Human Artificer Villain, 3/4
//!
//! When Victor Timely enters, you may cast target artifact, instant, or sorcery card with mana
//! value 4 or less from your graveyard without paying its mana cost. If that spell would be put
//! into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictorTimelyWilyTycoon
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::INSTANT),
                    Filter::Types(Types::SORCERY),
                ]),
                Filter::Whose(&Players::You),
                mana_value_at_most(4),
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
                                Filter::Types(Types::ARTIFACT),
                                Filter::Types(Types::INSTANT),
                                Filter::Types(Types::SORCERY),
                            ]),
                            mana_value_at_most(4),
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

    const TIMELY: &str = Card::VictorTimelyWilyTycoon;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Victor Timely: spell cast free from graveyard is exiled instead")
        .interaction(&[Card::LightningBolt])
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .hand(P0, &[TIMELY])
        .graveyard(P0, &[Card::LightningBolt])
        .actions(&[
            ME.casts(TIMELY),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, Card::LightningBolt, 1),
            ME.has(Zone::Graveyard, Card::LightningBolt, 0),
        ])];
}
