// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishkar's Expertise {4}{G}{G}
//! Sorcery
//!
//! Draw cards equal to the greatest power among creatures you control.
//! You may cast a spell with mana value 5 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishkarsExpertise
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ),
        },
        may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &const { CastTerms::FREE.spells(const { &mana_value_at_most(5) }) },
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BIG: &str = Card::CraterhoofBehemoth;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rishkar's Expertise offers no spell with mana value over 5")
                .interaction(&[BIG])
                .hand(P0, &[Card::RishkarsExpertise, BIG])
                .hand(P1, &[Prop::Artifact])
                .battlefield(P0, &[Card::Forest; 6])
                .actions(&[
                    ME.casts(Card::RishkarsExpertise),
                    Resolve,
                    ME.deciding(DecisionKind::Priority, 1),
                    ME.has(Zone::Hand, BIG, 1),
                    THEM.has(Zone::Hand, Prop::Artifact, 1),
                ]),
        ];
}
