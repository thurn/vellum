// Generated from the card store by `just card header`: notes go below the end marker.
//! Kari Zev's Expertise {1}{R}{R}
//! Sorcery
//!
//! Gain control of target creature or Vehicle until end of turn. Untap it. It gains haste until end
//! of turn.
//! You may cast a spell with mana value 2 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KariZevsExpertise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &const { CastTerms::FREE.spells(const { &mana_value_at_most(2) }) },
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
            Scenario::new("Kari Zev's Expertise offers no spell with mana value over 2")
                .interaction(&[BIG])
                .hand(P0, &[Card::KariZevsExpertise, BIG])
                .hand(P1, &[Prop::Artifact])
                .battlefield(P0, &[Card::Mountain; 3])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::KariZevsExpertise),
                    Resolve,
                    ME.has(Zone::Hand, BIG, 1),
                    THEM.has(Zone::Hand, Prop::Artifact, 1),
                ]),
        ];
}
