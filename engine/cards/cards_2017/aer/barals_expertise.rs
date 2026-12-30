// Generated from the card store by `just card header`: notes go below the end marker.
//! Baral's Expertise {3}{U}{U}
//! Sorcery
//!
//! Return up to three target artifacts and/or creatures to their owners' hands.
//! You may cast a spell with mana value 4 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaralsExpertise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &const { CastTerms::FREE.spells(const { &mana_value_at_most(4) }) },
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
            Scenario::new("Baral's Expertise offers no spell with mana value over 4")
                .interaction(&[BIG])
                .hand(P0, &[Card::BaralsExpertise, BIG])
                .hand(P1, &[Prop::Artifact])
                .battlefield(P0, &[Card::Island; 5])
                .actions(&[
                    ME.casts(Card::BaralsExpertise),
                    Resolve,
                    ME.deciding(DecisionKind::Priority, 1),
                    ME.has(Zone::Hand, BIG, 1),
                    THEM.has(Zone::Hand, Prop::Artifact, 1),
                ]),
        ];
}
