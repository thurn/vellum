// Generated from the card store by `just card header`: notes go below the end marker.
//! Coveted Prize {4}{B}
//! Sorcery
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
//! Search your library for a card, put it into your hand, then shuffle. If you have a full party,
//! you may cast a spell with mana value 4 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovetedPrize
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[
            search(you(), Filter::Any, Found::ItToHand),
            if_then(
                Condition::Compare(
                    Amount::Party(Players::You),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &may_cast_on(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Any),
                    &const { CastTerms::FREE.spells(const { &mana_value_at_most(4) }) },
                ),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIZE: &str = Card::CovetedPrize;
    const BOLT: &str = Card::LightningBolt;
    const BIG: &str = Card::CraterhoofBehemoth;
    const CLERIC: &str = Card::MotherOfRunes;
    const WARRIOR: &str = Card::BloodsoakedChampion;
    const WIZARD: &str = Card::SnapcasterMage;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Coveted Prize with a full party costs B and casts a cheap spell")
                .interaction(&[BOLT, BIG, CLERIC, WARRIOR, WIZARD])
                .hand(P0, &[PRIZE, BIG])
                .hand(P1, &[Prop::Artifact])
                .battlefield(P0, &[Card::Swamp, CLERIC, WARRIOR, WIZARD, Prop::Thief])
                .library(P0, &[BOLT, Card::Island])
                .actions(&[
                    ME.casts(PRIZE),
                    Resolve,
                    ME.picks(BOLT),
                    ME.deciding(DecisionKind::CastOffer, 2),
                    ME.chooses(DecisionKind::CastOffer, BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    ME.has(Zone::Hand, BIG, 1),
                ]),
        ];
}
