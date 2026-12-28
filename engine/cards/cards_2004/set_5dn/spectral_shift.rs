// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Shift {1}{U}
//! Instant
//!
//! Choose one —
//! • Change the text of target spell or permanent by replacing all instances of one basic land type
//! with another. (This effect lasts indefinitely.)
//! • Change the text of target spell or permanent by replacing all instances of one color word with
//! another. (This effect lasts indefinitely.)
//! Entwine {2} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralShift
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &change_text(target(), TextWords::LandTypes, Duration::Indefinite),
            &[TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any)],
        ),
        Mode::new(
            &change_text(target(), TextWords::Colors, Duration::Indefinite),
            &[TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any)],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIFT: &str = Card::SpectralShift;

    pub const SCENARIOS: &[Scenario] = &[
        // Both modes target the same Forest: its land type changes, then a color word.
        Scenario::new("Entwined Spectral Shift targets one permanent with both modes")
            .hand(P0, &[SHIFT])
            .battlefield(
                P0,
                &[Card::Forest, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SHIFT,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets(Card::Forest),
                ME.targets(Card::Forest),
                Resolve,
                ME.chooses_word(TextWord::LandType(Subtype::Forest)),
                ME.chooses_word(TextWord::LandType(Subtype::Island)),
                ME.chooses_word(TextWord::Color(Colors::RED)),
                ME.chooses_word(TextWord::Color(Colors::BLUE)),
                ME.has_subtype(Card::Forest, Subtype::Island, true),
                ME.has_subtype(Card::Forest, Subtype::Forest, false),
            ]),
    ];
}
