// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Researcher {2}{B}
//! Creature — Troll Warlock, 3/3
//!
//! At the beginning of your upkeep, surveil 1. Then if there are three or more creature cards in
//! your graveyard, this creature becomes prepared. (While it's prepared, you may cast a copy of its
//! spell. Doing so unprepares it.)
//!
//! Reanimate {B}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control. You lose life
//! equal to that card's mana value.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::GraveResearcherReanimate,
    PrintedShape::GraveResearcher,
    &[
        Printed::GraveResearcher
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        surveil(you(), 1),
                        if_then(
                            Condition::Compare(
                                Amount::Count(&cards_in(
                                    Zone::Graveyard,
                                    &Players::You,
                                    creature(),
                                )),
                                Comparison::AtLeast,
                                Amount::Fixed(3),
                            ),
                            &PREPARE,
                        ),
                    ]),
                ),
            ])
            .wordings(&[Wording::of(0).joined(&[Join::StopThen])]),
        Printed::Reanimate.abilities(&[Ability::spell()
            .target(&TargetSpec::graveyard_card(creature()))
            .effect(&sequence(&[
                put_onto_battlefield(&onto_battlefield_under(target(), you())),
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::ManaValue(target()),
                },
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Grave Researcher surveils a third creature card and is prepared")
                .interaction(&[Card::GrizzlyBears])
                .battlefield(P0, &[Card::GraveResearcherReanimate])
                .graveyard(P0, &[Card::GrizzlyBears; 2])
                .library(P0, &[Card::GrizzlyBears, Card::Swamp, Card::Swamp])
                .library(P1, &[Card::Island; 2])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.picks_up_to(Card::GrizzlyBears),
                    ME.has(Zone::Exile, "Reanimate", 1),
                ]),
        ];
}
