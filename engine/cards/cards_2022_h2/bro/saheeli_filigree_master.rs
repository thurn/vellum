// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli, Filigree Master {2}{U}{R}
//! Legendary Planeswalker — Saheeli, loyalty 3
//!
//! +1: Scry 1. You may tap an untapped artifact you control. If you do, draw a card.
//! −2: Create two 1/1 colorless Thopter artifact creature tokens with flying. They gain haste until
//! end of turn.
//! −4: You get an emblem with "Artifact creatures you control get +1/+1" and "Artifact spells you
//! cast cost {1} less to cast."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saheeli, Filigree Master
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();
pub static EMBLEM: CardDef = card(
    "Saheeli, Filigree Master Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ARTIFACT),
            SpellCost::Less(1),
        )),
    ])],
);

pub static CARD: CardDef = Printed::SaheeliFiligreeMaster
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            scry(you(), 1),
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::tap_n(Filter::Types(Types::ARTIFACT), 1)]),
            ),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            create_tokens(you(), &THOPTER, 2),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::activated(Cost::loyalty(-4)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&THOPTER, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAHEELI: &str = Card::SaheeliFiligreeMaster;
    const BULWARK: &str = Card::CoastalBulwark;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("two emblems stack to reduce an artifact spell by {2} and give +2/+2")
        .interaction(&[BULWARK])
        .permanents(
            P0,
            &[Permanent::new(SAHEELI).counters(CounterKind::Loyalty, 8)],
        )
        .hand(P0, &[BULWARK])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island])
        .actions(&[
            ME.activates(SAHEELI, 2),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(SAHEELI, 2),
            Resolve,
            ME.casts(BULWARK),
            Resolve,
            ME.pt(BULWARK, 3, 5),
        ])];
}
