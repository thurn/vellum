// Generated from the card store by `just card header`: notes go below the end marker.
//! Escaped Shapeshifter {3}{U}{U}
//! Creature — Shapeshifter, 3/4
//!
//! As long as an opponent controls a creature with flying not named Escaped Shapeshifter, this
//! creature has flying. The same is true for first strike, trample, and protection from any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures of its controller's opponents that lend it what they have.
const LENDERS: LentFrom = LentFrom::Battlefield(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
    Filter::Not(&Filter::Named(Card::EscapedShapeshifter)),
]));

pub static CARD: CardDef = Printed::EscapedShapeshifter
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[
            Modification::BorrowKeywords {
                keywords: Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::TRAMPLE),
                from: &LENDERS,
            },
            Modification::BorrowColorProtection(&LENDERS),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAPESHIFTER: &str = Card::EscapedShapeshifter;

    pub const SCENARIOS: &[Scenario] = &[
        // Only a creature with flying can block one, so it has what the attacker lends it.
        Scenario::new("Escaped Shapeshifter blocks the flier that lends it flying")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SHAPESHIFTER])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                THEM.attacks_with(Prop::Flier),
                ME.chooses(DecisionKind::Blocker, SHAPESHIFTER),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
        // Levitation is newer, but what the Shapeshifter has depends on it (see CR 613.8a).
        Scenario::new("Escaped Shapeshifter has flying from a newer Levitation")
            .interaction(&[Card::Levitation])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SHAPESHIFTER])
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P1, &[Card::Levitation])
            .actions(&[
                THEM.casts(Card::Levitation),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, SHAPESHIFTER),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
        // White Knight has protection from black, so a black spell can target it no more than it can
        // the Shapeshifter: only the Bears and the Giant are
        // left.
        Scenario::new(
            "Escaped Shapeshifter has protection from the color an opponent's creature has",
        )
        .interaction(&[Card::WhiteKnight, Card::Terminate])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SHAPESHIFTER, Card::GrizzlyBears, Card::HillGiant])
        .battlefield(P1, &[Card::WhiteKnight, Card::Swamp, Card::Mountain])
        .hand(P1, &[Card::Terminate])
        .actions(&[
            THEM.casts(Card::Terminate),
            THEM.deciding(DecisionKind::Target, 2),
            THEM.targets(Card::GrizzlyBears),
            Resolve,
            ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
        ]),
        // Beloved Chaplain has protection from creatures, which is no color: the Chaplain can still
        // block the Shapeshifter.
        Scenario::new("Escaped Shapeshifter borrows no protection from creatures")
            .interaction(&[Card::BelovedChaplain])
            .battlefield(P0, &[SHAPESHIFTER])
            .battlefield(P1, &[Card::BelovedChaplain])
            .actions(&[
                ME.attacks_with(SHAPESHIFTER),
                THEM.chooses(DecisionKind::Blocker, Card::BelovedChaplain),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
