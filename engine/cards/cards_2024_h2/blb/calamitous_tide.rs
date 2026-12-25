// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamitous Tide {4}{U}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owners' hands. Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalamitousTide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            return_to_hand(target()),
            draw(you(), 2),
            discard(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TIDE: &str = Card::CalamitousTide;
    const SPIRIT: &str = "Spirit Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The returned token is in its owner's hand until the spell has resolved, and is no
        // card to discard, so only Spiritual Visit and the two drawn cards are offered.
        Scenario::new("Calamitous Tide offers no returned token to discard")
            // Spiritual Visit declares the Spirit Token.
            .interaction(&[Card::SpiritualVisit])
            .battlefield(P0, &[Card::Island; 6])
            .permanents(P0, &[Permanent::token(SPIRIT)])
            .hand(P0, &[TIDE, Card::SpiritualVisit])
            .library(P0, &[Card::GrizzlyBears, Card::Mountain])
            .actions(&[
                ME.casts(TIDE),
                ME.target_count(1),
                ME.targets(SPIRIT),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.picks(Card::Mountain),
                ME.has(Zone::Hand, Card::GrizzlyBears, 1),
            ]),
    ];
}
