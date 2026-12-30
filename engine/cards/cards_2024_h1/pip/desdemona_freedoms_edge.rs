// Generated from the card store by `just card header`: notes go below the end marker.
//! Desdemona, Freedom's Edge {2}{R}{W}
//! Legendary Creature — Human Rogue, 3/4
//!
//! Vigilance
//! Whenever Desdemona attacks, target creature card in your graveyard that's an artifact or that
//! has mana value 3 or less gains escape until end of turn. The escape cost is equal to its mana
//! cost plus exile two other cards from your graveyard. (You may cast it from your graveyard for
//! its escape cost this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_SMALL_CREATURE: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
    ]),
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::DesdemonaFreedomsEdge
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::graveyard_card(ARTIFACT_OR_SMALL_CREATURE))
        .effect(&modify(
            target(),
            &[Modification::GrantEscapeFor(2)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DESDEMONA: &str = Card::DesdemonaFreedomsEdge;
    const BEARS: &str = Prop::GreenCreature;

    /// The cast for the escape Desdemona gives.
    const GRANTED: Castings = Castings::NONE.with_keyed(3);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a card Desdemona gives escape is cast by exiling two other cards")
            .battlefield(P0, &[DESDEMONA, Card::Forest, Card::Forest])
            .graveyard(P0, &[BEARS, Card::Island, Card::Mountain])
            .actions(&[
                ME.attacks_with(DESDEMONA),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                Action::Cast {
                    player: P0,
                    card: BEARS,
                    face: FaceIx::FRONT,
                    costs: GRANTED,
                },
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Exile, Card::Island, 1),
                ME.has(Zone::Exile, Card::Mountain, 1),
            ]),
        Scenario::new("the escape Desdemona gives outlasts Desdemona")
            .interaction(&[Card::Murder])
            .hand(P0, &[Card::Murder])
            .battlefield(
                P0,
                &[
                    DESDEMONA,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .graveyard(P0, &[BEARS, Card::Island, Card::Mountain])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(DESDEMONA),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(Card::Murder),
                ME.controls(DESDEMONA, 0),
                Action::Cast {
                    player: P0,
                    card: BEARS,
                    face: FaceIx::FRONT,
                    costs: GRANTED,
                },
                ME.chooses(DecisionKind::ChooseObject, Card::Island),
                ME.chooses(DecisionKind::ChooseObject, DESDEMONA),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Exile, Card::Island, 1),
            ]),
    ];
}
