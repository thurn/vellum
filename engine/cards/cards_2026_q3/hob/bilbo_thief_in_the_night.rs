// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo, Thief in the Night {1}{U}
//! Legendary Creature — Halfling Rogue, 2/2
//!
//! Spells you cast from anywhere other than your hand cost {1} less to cast.
//! Whenever Bilbo attacks, you may cast an artifact, instant, or sorcery spell from your graveyard.
//! If an instant or sorcery spell cast this way would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An artifact, instant, or sorcery spell."
const ARTIFACT_INSTANT_OR_SORCERY: Filter = Filter::Types(
    Types::ARTIFACT
        .union(Types::INSTANT)
        .union(Types::SORCERY),
);

/// "If an instant or sorcery spell cast this way would be put into your graveyard, exile it
/// instead."
const FROM_YOUR_GRAVEYARD: CastTerms = CastTerms::PLAIN
    .spells(&ARTIFACT_INSTANT_OR_SORCERY)
    .exiled_instead_if(&const { instant_or_sorcery() });

pub static CARD: CardDef = Printed::BilboThiefInTheNight
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::CastFromOutsideHand,
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::ATTACKS).effect(&may_cast_on(
            you(),
            cards_in(Zone::Graveyard, &you(), Filter::Any),
            &FROM_YOUR_GRAVEYARD,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BILBO: &str = Card::BilboThiefInTheNight;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A sorcery cast from your graveyard costs {1} less and is exiled")
            .interaction(&[Card::Divination])
            .battlefield(P0, &[BILBO, Card::Island, Card::Island])
            .graveyard(P0, &[Card::Divination])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.attacks_with(BILBO),
                ME.chooses(DecisionKind::CastOffer, Card::Divination),
                Resolve,
                ME.tapped(Card::Island, 2),
                ME.has(Zone::Exile, Card::Divination, 1),
            ]),
        Scenario::new("A countered artifact spell cast this way goes to the graveyard")
            .interaction(&[Card::MindStone])
            .battlefield(P0, &[BILBO, Card::Island])
            .graveyard(P0, &[Card::MindStone])
            .hand(P1, &[Card::Counterspell])
            .battlefield(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.attacks_with(BILBO),
                ME.chooses(DecisionKind::CastOffer, Card::MindStone),
                THEM.casts(Card::Counterspell),
                ME.has(Zone::Graveyard, Card::MindStone, 1),
            ]),
        Scenario::new("An opponent's spell from their graveyard costs what it says")
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[Card::ThinkTwice])
            .battlefield(P0, &[BILBO])
            .battlefield(P1, &[Card::Island; 4])
            .graveyard(P1, &[Card::ThinkTwice])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                Action::Cast {
                    player: P1,
                    card: Card::ThinkTwice,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                THEM.tapped(Card::Island, 3),
            ]),
        Scenario::new("A spell you cast from your hand costs what it says")
            .interaction(&[Card::Divination])
            .battlefield(P0, &[BILBO, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Card::Divination])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::Divination),
                Resolve,
                ME.tapped(Card::Island, 3),
            ]),
    ];
}
