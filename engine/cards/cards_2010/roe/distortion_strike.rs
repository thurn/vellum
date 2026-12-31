// Generated from the card store by `just card header`: notes go below the end marker.
//! Distortion Strike {U}
//! Sorcery
//!
//! Target creature gets +1/+0 until end of turn and can't be blocked this turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistortionStrike
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::rebound(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Distortion Strike that loses its target goes to the graveyard without rebounding",
    )
    .interaction(&[Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Island, Card::Memnite])
    .hand(P0, &[Card::DistortionStrike])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Mountain])
    .hand(P1, &[Card::LightningBolt])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::DistortionStrike),
        Action::cast(P1, Card::LightningBolt),
        Action::choose(P1, DecisionKind::Target, Card::Memnite),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::Memnite),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::DistortionStrike),
            count: 1,
        }),
    ])];
}
