// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge of Strength {R}{G}
//! Instant
//!
//! As an additional cost to cast this spell, discard a red or green card.
//! Target creature gains trample and gets +X/+0 until end of turn, where X is that creature's mana
//! value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurgeOfStrength
    .additional_cost(&[CostPart::discard(Filter::AnyOf(&[
        Filter::Colors(Colors::RED),
        Filter::Colors(Colors::GREEN),
    ]))])
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::pt_by(
                    &Amount::ManaValue(target()),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The creature's mana value is added to its power")
                .hand(P0, &[Card::SurgeOfStrength, Prop::GreenCreature])
                .battlefield(P0, &[Card::Mountain, Card::Forest, Prop::Flier])
                .actions(&[
                    ME.casts(Card::SurgeOfStrength),
                    Resolve,
                    ME.pt(Prop::Flier, 6, 1),
                    ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ]),
        ];
}
