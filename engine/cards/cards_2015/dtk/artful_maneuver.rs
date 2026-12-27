// Generated from the card store by `just card header`: notes go below the end marker.
//! Artful Maneuver {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 220d00309d43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtfulManeuver
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::rebound(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::ArtfulManeuver;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Artful Maneuver rebounds with a new target across the table")
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Vanilla])
            .hand(P0, &[SPELL])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(SPELL),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 4, 3),
                ME.has(Zone::Exile, SPELL, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(3, TurnStep::Upkeep),
                ME.pt(Prop::Vanilla, 2, 1),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, SPELL),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.pt(Prop::GreenCreature, 4, 4),
                ME.has(Zone::Exile, SPELL, 0),
                ME.has(Zone::Graveyard, SPELL, 1),
            ]),
        Scenario::new("Declining rebound leaves Artful Maneuver in exile")
            .at(1, P0, TurnStep::End)
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Vanilla])
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has(Zone::Exile, SPELL, 1),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
    ];
}
