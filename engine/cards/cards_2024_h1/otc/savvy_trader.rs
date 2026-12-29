// Generated from the card store by `just card header`: notes go below the end marker.
//! Savvy Trader {3}{G}
//! Creature — Human Citizen, 3/3
//!
//! When this creature enters, exile target permanent card from your graveyard. You may play that
//! card for as long as it remains exiled.
//! Spells you cast from anywhere other than your hand cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavvyTrader
    .abilities(&[
        when_enters(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ]))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::CastFromOutsideHand,
            SpellCost::Less(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRADER: &str = Card::SavvyTrader;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The exiled card is cast for 1 less")
            .battlefield(P0, &[Card::Forest; 5])
            .graveyard(P0, &[BEARS])
            .hand(P0, &[TRADER])
            .actions(&[
                ME.casts(TRADER),
                Resolve,
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
    ];
}
