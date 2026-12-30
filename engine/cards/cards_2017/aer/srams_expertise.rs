// Generated from the card store by `just card header`: notes go below the end marker.
//! Sram's Expertise {2}{W}{W}
//! Sorcery
//!
//! Create three 1/1 colorless Servo artifact creature tokens.
//! You may cast a spell with mana value 3 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sram's Expertise
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::SramsExpertise
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SERVO, 3),
        may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &const { CastTerms::FREE.spells(const { &mana_value_at_most(3) }) },
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SERVO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BIG: &str = Card::CraterhoofBehemoth;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sram's Expertise offers no spell with mana value over 3")
                .interaction(&[BIG])
                .hand(P0, &[Card::SramsExpertise, BIG])
                .hand(P1, &[Prop::Artifact])
                .battlefield(P0, &[Card::Plains; 4])
                .actions(&[
                    ME.casts(Card::SramsExpertise),
                    Resolve,
                    ME.deciding(DecisionKind::Priority, 1),
                    ME.has(Zone::Hand, BIG, 1),
                    THEM.has(Zone::Hand, Prop::Artifact, 1),
                ]),
        ];
}
