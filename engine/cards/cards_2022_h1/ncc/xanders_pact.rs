// Generated from the card store by `just card header`: notes go below the end marker.
//! Xander's Pact {4}{B}{B}
//! Sorcery
//!
//! Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When
//! you do, copy this spell.)
//! Each opponent exiles the top card of their library. You may cast spells from among those cards
//! this turn. If you cast a spell this way, pay life equal to that spell's mana value rather than
//! pay its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XandersPact
    .casting(&[CastingOption::Casualty(2)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&each_opponent(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.pay_life_mana_value().worded_this_turn(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PACT: &str = Card::XandersPact;

    /// Casts `card` from exile for life, the only cost that is offered.
    const fn for_life(card: &'static str) -> Action {
        Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::FREE,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The caster has no mana left, so only life can pay for the creature, whose mana value
        // is 2.
        Scenario::new("Xander's Pact casts the exiled card for its mana value in life")
            .battlefield(P0, &[Card::Swamp; 6])
            .hand(P0, &[PACT])
            .library(P1, &[Prop::Vanilla, Card::Island])
            .actions(&[
                ME.casts(PACT),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                for_life(Prop::Vanilla),
                ME.life(18),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.life(18),
            ]),
        // Each opponent's card is permitted on its own: casting one leaves the other.
        Scenario::new("Xander's Pact lets the cards of two opponents be cast one after the other")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 6])
            .hand(P0, &[PACT])
            .library(P1, &[Prop::Vanilla, Card::Island])
            .library(P2, &[Prop::Flier, Card::Island])
            .actions(&[
                ME.casts(PACT),
                Resolve,
                ME.has_cards(Zone::Library, 1),
                for_life(Prop::Vanilla),
                Resolve,
                ME.life(18),
                Player(P2).has(Zone::Exile, Prop::Flier, 1),
                for_life(Prop::Flier),
                Resolve,
                ME.life(15),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
            ]),
        // The copy resolves first and exiles the top card, and the original exiles the next.
        Scenario::new("Xander's Pact with casualty paid exiles two cards of an opponent")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Flier,
                ],
            )
            .hand(P0, &[PACT])
            .library(P1, &[Prop::Vanilla, Prop::GreenCreature, Card::Island])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: PACT,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                Resolve,
                THEM.has_cards(Zone::Exile, 1),
                Resolve,
                THEM.has_cards(Zone::Exile, 2),
                for_life(Prop::Vanilla),
                Resolve,
                for_life(Prop::GreenCreature),
                Resolve,
                ME.life(16),
            ]),
    ];
}
