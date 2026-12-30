// Generated from the card store by `just card header`: notes go below the end marker.
//! Reinterpret {2}{U}{R}
//! Instant
//!
//! Counter target spell. You may cast a spell with equal or lesser mana value from your hand
//! without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reinterpret
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            // The limit is on the spell cast, not the card (see CR 601.3e).
            Effect::MayCast {
                player: you(),
                card: cards_in(Zone::Hand, &you(), Filter::Any),
                terms: &CastTerms::FREE,
                free_below: Some(Amount::Plus(1, &Amount::ManaValue(target()))),
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: false,
                instead: None,
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REINTERPRET: &str = Card::Reinterpret;
    const DEBATE: &str = Card::HeatedDebate;
    const BEARS: &str = Prop::GreenCreature;
    const WOLF: &str = Prop::GreenWhiteCreature;
    const BLADE: &str = Prop::FlashCreature;
    const FORESTS: [&str; 2] = [Card::Forest; 2];
    const LANDS: [&str; 4] = [Card::Island, Card::Island, Card::Mountain, Card::Mountain];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Reinterpret counters a spell and casts one no larger")
            .battlefield(P0, &FORESTS)
            .hand(P0, &[BEARS])
            .battlefield(P1, &LANDS)
            .hand(P1, &[REINTERPRET, WOLF, BLADE])
            .actions(&[
                ME.casts(BEARS),
                THEM.casts(REINTERPRET),
                Resolve,
                THEM.chooses(DecisionKind::CastOffer, WOLF),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                THEM.controls(WOLF, 1),
                THEM.has(Zone::Hand, BLADE, 1),
            ]),
        Scenario::new("A spell that can't be countered still sets the mana value")
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[DEBATE])
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    BEARS,
                ],
            )
            .hand(P1, &[REINTERPRET, BLADE])
            .interaction(&[DEBATE])
            .actions(&[
                ME.casts(DEBATE),
                THEM.casts(REINTERPRET),
                Resolve,
                THEM.chooses(DecisionKind::CastOffer, BLADE),
                Resolve,
                THEM.controls(BLADE, 1),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
