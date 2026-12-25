// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza, Planeswalker
//! Legendary Planeswalker — Urza, loyalty 7
//!
//! You may activate the loyalty abilities of Urza twice each turn rather than only once.
//! +2: Artifact, instant, and sorcery spells you cast this turn cost {2} less to cast. You gain 2
//! life.
//! +1: Draw two cards, then discard a card.
//! 0: Create two 1/1 colorless Soldier artifact creature tokens.
//! −3: Exile target nonland permanent.
//! −10: Artifacts and planeswalkers you control gain indestructible until end of turn. Destroy all
//! nonland permanents.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierTokenC.card();

/// "You may activate the loyalty abilities of Urza twice each turn rather than only once."
static TWICE_EACH_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::This,
        rule: PermanentRule::ActivateLoyaltyTwice,
    },
    when: When::AsUsual,
};

/// "Artifacts and planeswalkers you control".
const YOUR_ARTIFACTS_AND_PLANESWALKERS: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT.union(Types::PLANESWALKER)),
    yours(),
]);

/// "Nonland permanent".
const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = card_with_shape(
    Card::UrzaPlaneswalker,
    PrintedShape::UrzaPlaneswalker,
    &[Printed::UrzaPlaneswalker
        .abilities(&[
            Ability::rule_change(&TWICE_EACH_TURN),
            Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
                change_rule(
                    &RuleChange::spell_costs(
                        Players::You,
                        Filter::Types(Types::ARTIFACT.union(Types::INSTANT.union(Types::SORCERY))),
                        SpellCost::Less(2),
                    ),
                    Duration::EndOfTurn,
                ),
                gain_life(you(), 2),
            ])),
            Ability::activated(Cost::loyalty(1))
                .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
            Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &SOLDIER, 2)),
            Ability::activated(Cost::loyalty(-3))
                .target(&TargetSpec::one(TargetKind::Permanent, NONLAND))
                .effect(&exile(target())),
            Ability::activated(Cost::loyalty(-10)).effect(&sequence(&[
                modify(
                    permanents(YOUR_ARTIFACTS_AND_PLANESWALKERS),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                destroy(permanents(NONLAND)),
            ])),
        ])
        .wordings(&[Wording::of(2).joined(&[Join::Then])])],
)
.creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const URZA: &str = Card::UrzaPlaneswalker;
    const LORD: &str = Card::UrzaLordProtector;
    const STONE: &str = Card::TheMightstoneAndWeakstone;

    /// Urza is never a card of its own: P0's Lord Protector and Mightstone meld into it on
    /// P0's first turn ([`MELD`]), with seven Plains to pay for it.
    const READY: Scenario = Scenario::setup()
        .interaction(&[LORD, STONE])
        .permanents(P0, &[Permanent::new(LORD), Permanent::new(STONE)])
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .library(P0, &[Card::Plains, Card::Plains, Card::Plains])
        .library(P1, &[Card::Island, Card::Island]);

    /// The actions that meld them with Lord Protector's {7} ability.
    const MELD: [Action; 2] = [
        ME.activates(LORD, 1),
        Resolve,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Loyalty 7: +2 to 9, then 0 again, and no third. With the lands tapped to meld, P0 can
        // then only pass. On P0's next turn Urza activates again.
        READY
            .titled("Urza activates two loyalty abilities each turn and no third")
            .actions(&[
                MELD[0],
                MELD[1],
                ME.activates(URZA, 1),
                Resolve,
                ME.life(22),
                ME.activates(URZA, 3),
                Resolve,
                ME.deciding(DecisionKind::Priority, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(URZA, 3),
                Resolve,
            ]),
        // The Priest reads the combined back face, which is no creature, not Lord Protector.
        READY
            .titled("Urza melds past Containment Priest")
            .interaction(&[LORD, STONE, Card::ContainmentPriest])
            .battlefield(P1, &[Card::ContainmentPriest])
            .actions(&[MELD[0], MELD[1], ME.has(Zone::Battlefield, URZA, 1)]),
    ];
}
