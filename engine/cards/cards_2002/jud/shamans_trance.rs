// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaman's Trance {2}{R}
//! Instant
//!
//! Other players can't play lands or cast spells from their graveyards this turn. You may play
//! lands and cast spells from other players' graveyards this turn as though those cards were in
//! your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamansTrance
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_rule(
            &RuleChange {
                players: Players::EachOpponent,
                what: Governed::PlayFromZone {
                    zones: ZoneSet::GRAVEYARD,
                },
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::PlayOtherGraveyardsAsYours,
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // "You can use Flashback on cards to cast them." Firebolt has flashback {4}{R}.
        Scenario::new("you cast a card from an opponent's graveyard with its flashback")
            .interaction(&[Card::Firebolt])
            .battlefield(P0, &[Card::Mountain; 8])
            .hand(P0, &[Card::ShamansTrance])
            .graveyard(P1, &[Card::Firebolt])
            .actions(&[
                ME.casts(Card::ShamansTrance),
                Resolve,
                Action::Cast {
                    player: P0,
                    card: Card::Firebolt,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                THEM.has(Zone::Exile, Card::Firebolt, 1),
            ]),
    ];
}
