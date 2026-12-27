// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda, Host of Herons {2}{G}{W}{W}
//! Legendary Creature — Angel, 5/5
//!
//! Flying, hexproof
//! Spells and abilities your opponents control can't cause you to sacrifice permanents.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardaHostOfHerons
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantCauseSacrifice,
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Each opponent who may sacrifice to stop a Zombie is not asked, so Acererak's
        // controller gets the token and the creature stays.
        Scenario::new("Sigarda stops each opponent's optional sacrifice")
            .interaction(&[Card::AcererakTheArchlich])
            .battlefield(P0, &[Card::AcererakTheArchlich])
            .battlefield(P1, &[Card::SigardaHostOfHerons, Prop::Flier])
            .actions(&[
                ME.attacks_with(Card::AcererakTheArchlich),
                Resolve,
                ME.controls("Zombie Token", 1),
                THEM.controls(Prop::Flier, 1),
            ]),
        // Each opponent who may sacrifice to stop a Zombie is not asked, so Acererak's
        // controller gets the token and the creature stays.
        Scenario::new("Tamiyo stops each opponent's optional sacrifice")
            .interaction(&[Card::AcererakTheArchlich, Card::TamiyoCollectorOfTales])
            .battlefield(P0, &[Card::AcererakTheArchlich])
            .battlefield(P1, &[Card::TamiyoCollectorOfTales, Prop::Flier])
            .actions(&[
                ME.attacks_with(Card::AcererakTheArchlich),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                Resolve,
                ME.controls("Zombie Token", 1),
                THEM.controls(Prop::Flier, 1),
            ]),
    ];
}
