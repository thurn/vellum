// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Rattlewurm {2}{G}{G}
//! Creature — Wurm, 6/5
//!
//! Colossal Rattlewurm has flash as long as you control a Desert.
//! Trample
//! {1}{G}, Exile this card from your graveyard: Search your library for a Desert card, put it onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_DESERT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Desert),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::ColossalRattlewurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(A_DESERT),
            modifications: &[Modification::AddKeywords(Keywords::FLASH)],
        }),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&search(
            you(),
            Filter::Subtype(Subtype::Desert),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WURM: &str = Card::ColossalRattlewurm;
    const DESERT: &str = Card::LushOasis;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("has flash on the battlefield while you control a Desert")
            .interaction(&[DESERT])
            .battlefield(P0, &[WURM, DESERT])
            .actions(&[ME.controls(WURM, 1)]),
        Scenario::new("has no flash on the battlefield without a Desert")
            .battlefield(P0, &[WURM, Card::Forest])
            .actions(&[ME.controls(WURM, 1)]),
        Scenario::new("casts at instant speed while you control a Desert")
            .interaction(&[DESERT])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[WURM])
            .battlefield(P0, &[DESERT, Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(WURM),
                advance_to(2, TurnStep::BeginningOfCombat),
                ME.controls(WURM, 1),
            ]),
    ];
}
