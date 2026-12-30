// Generated from the card store by `just card header`: notes go below the end marker.
//! Standard Bearer {1}{W}
//! Creature — Human Flagbearer, 1/1
//!
//! While an opponent is choosing targets as part of casting a spell they control or activating an
//! ability they control, that player must choose at least one Flagbearer on the battlefield if
//! able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StandardBearer
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::MustTarget(permanents(Filter::Subtype(Subtype::Flagbearer))),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARER: &str = Card::StandardBearer;

    pub const SCENARIOS: &[Scenario] = &[
        // The only legal target is chosen without a question.
        Scenario::new("An opponent's spell must target Standard Bearer")
            .battlefield(P0, &[Card::Plains])
            .battlefield(P1, &[BEARER, Prop::Flier])
            .hand(P0, &[Prop::Sorcery])
            .actions(&[
                ME.casts(Prop::Sorcery),
                Resolve,
                THEM.controls(BEARER, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
        Scenario::new("The other player's spell must target Standard Bearer")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[BEARER, Prop::Flier])
            .battlefield(P1, &[Card::Plains, Prop::Vanilla])
            .hand(P1, &[Prop::Sorcery])
            .actions(&[
                THEM.casts(Prop::Sorcery),
                Resolve,
                ME.controls(BEARER, 0),
                ME.controls(Prop::Flier, 1),
            ]),
        Scenario::new("Standard Bearer's controller may target anything")
            .battlefield(P0, &[BEARER, Card::Plains])
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[Prop::Sorcery])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.controls(Prop::Flier, 0),
            ]),
        Scenario::new("Standard Bearer of a third player must be targeted too")
            .seats(3)
            .battlefield(P0, &[Card::Plains])
            .battlefield(P1, &[Prop::Flier])
            .battlefield(P2, &[BEARER])
            .hand(P0, &[Prop::Sorcery])
            .actions(&[
                ME.casts(Prop::Sorcery),
                Resolve,
                THEM.controls(Prop::Flier, 1),
                Player(P2).controls(BEARER, 0),
            ]),
    ];
}
