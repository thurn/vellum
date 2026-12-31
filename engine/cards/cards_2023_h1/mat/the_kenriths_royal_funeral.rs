// Generated from the card store by `just card header`: notes go below the end marker.
//! The Kenriths' Royal Funeral {2}{W}{B}
//! Legendary Enchantment
//!
//! When The Kenriths' Royal Funeral enters, exile up to two target legendary creature cards from
//! your graveyard. You draw X cards and you lose X life, where X is the greatest mana value among
//! cards exiled this way.
//! Legendary spells you cast cost {1} less to cast for each card exiled with The Kenriths' Royal
//! Funeral.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = exiled_with_this();
const GREATEST: Amount = Amount::Greatest(Stat::ManaValue, &target());

pub static CARD: CardDef = Printed::TheKenrithsRoyalFuneral
    .abilities(&[
        // X is read from the targets before they move: each draw or life loss replaces what
        // "those" names, and the cards exiled with this would also count an earlier trigger's.
        when_enters(&sequence(&[
            Effect::Draw {
                player: you(),
                count: GREATEST,
            },
            Effect::LoseLife {
                player: you(),
                amount: GREATEST,
            },
            exile_linked(target()),
        ]))
        .target(
            &TargetSpec::graveyard_card(Filter::All(&[
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))
            .range(0, 2),
        ),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Supertypes(Supertypes::LEGENDARY),
            SpellCost::LessBy(&Amount::Count(&EXILED)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YARGLE: &str = Card::YargleGluttonOfUrborg;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Kenriths' Royal Funeral discounts legends for the card it exiled")
                .interaction(&[YARGLE])
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
                )
                .battlefield(P0, &[Card::Swamp; 4])
                .hand(P0, &[Card::TheKenrithsRoyalFuneral, YARGLE])
                .graveyard(P0, &[YARGLE])
                .library(P0, &[Card::Island; 5])
                .actions(&[
                    ME.casts(Card::TheKenrithsRoyalFuneral),
                    Resolve,
                    ME.target_count(1),
                    Resolve,
                    ME.casts(YARGLE),
                    Resolve,
                    ME.controls(YARGLE, 1),
                ]),
        ];
}
