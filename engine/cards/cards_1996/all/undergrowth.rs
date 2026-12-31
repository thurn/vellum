// Generated from the card store by `just card header`: notes go below the end marker.
//! Undergrowth {G}
//! Instant
//!
//! As an additional cost to cast this spell, you may pay {2}{R}.
//! Prevent all combat damage that would be dealt this turn. If this spell's additional cost was
//! paid, this effect doesn't affect combat damage that would be dealt by red creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Undergrowth
    .casting(&[CastingOption::Additional {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Additional),
        &prevent_all_combat_damage(
            permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Colors(Colors::RED)),
            ])),
            PreventSide::By,
        ),
        &prevent_damage(
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            ),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UNDERGROWTH: &str = Card::Undergrowth;
    const OGRE: &str = Card::GrayOgre;

    /// Casts it and pays its additional cost.
    const PAID: Action = Action::Cast {
        player: P0,
        card: UNDERGROWTH,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    /// A red 2/2 attacks, a green 2/2 blocks it, and `cast` resolves before damage. The red creature
    /// survives, and `blocker` says what becomes of the other.
    const fn blocked_ogre(cast: Action, blocker: Action) -> [Action; 11] {
        [
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OGRE),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            advance_to(1, TurnStep::DeclareBlockers),
            cast,
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            ME.controls(OGRE, 1),
            blocker,
        ]
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Undergrowth without its additional cost prevents red creatures' damage too")
            .interaction(&[OGRE])
            .hand(P0, &[UNDERGROWTH])
            .battlefield(P0, &[OGRE, Card::Forest])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&blocked_ogre(
                ME.casts(UNDERGROWTH),
                THEM.controls(Prop::GreenCreature, 1),
            )),
        Scenario::new("Undergrowth with its additional cost paid lets a red creature deal damage")
            .interaction(&[OGRE])
            .hand(P0, &[UNDERGROWTH])
            .battlefield(
                P0,
                &[
                    OGRE,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&blocked_ogre(
                PAID,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            )),
    ];
}
