// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyway Robber {3}{U}
//! Creature — Bird Rogue, 3/3
//!
//! Flying
//! Escape—{3}{U}, Exile five other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with "Whenever this creature deals combat damage to a player, you may cast
//! an artifact, instant, or sorcery spell from among cards exiled with this creature without paying
//! its mana cost."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_INSTANT_OR_SORCERY: Filter =
    Filter::Types(Types::ARTIFACT.union(Types::INSTANT).union(Types::SORCERY));

pub static CARD: CardDef = Printed::SkywayRobber
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::escape(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Paid(CastingKind::Escape)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    // The cards exiled with it are those that its escape cost exiled (see CR 607.2q).
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may_cast_on(
            you(),
            exiled_with_this(),
            &const { CastTerms::FREE.spells(&ARTIFACT_INSTANT_OR_SORCERY) },
        )),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{U}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROBBER: &str = Card::SkywayRobber;

    pub const SCENARIOS: &[Scenario] = &[
        // Escape exiled a creature, three lands and an artifact, of which only the artifact can be
        // cast.
        Scenario::new("Skyway Robber casts an artifact that its escape cost exiled")
            .battlefield(P0, &[Card::Island; 4])
            .graveyard(
                P0,
                &[
                    ROBBER,
                    Prop::Equipment,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Island; 5])
            .library(P1, &[Card::Island; 5])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: ROBBER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.has_cards(Zone::Exile, 5),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ROBBER),
                advance_to(3, TurnStep::CombatDamage),
                THEM.life(17),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Equipment),
                Resolve,
                ME.controls(Prop::Equipment, 1),
                ME.has_cards(Zone::Exile, 4),
            ]),
        // A Robber cast from the hand did not escape, so it has no such ability.
        Scenario::new("Skyway Robber cast from the hand has no triggered ability")
            .battlefield(P0, &[Card::Island; 4])
            .hand(P0, &[ROBBER])
            .library(P0, &[Card::Island; 5])
            .library(P1, &[Card::Island; 5])
            .actions(&[
                ME.casts(ROBBER),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ROBBER),
                advance_to(3, TurnStep::CombatDamage),
                THEM.life(17),
                stack(0),
            ]),
    ];
}
