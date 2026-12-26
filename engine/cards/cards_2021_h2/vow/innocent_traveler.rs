// Generated from the card store by `just card header`: notes go below the end marker.
//! Innocent Traveler {2}{B}{B}
//! Creature — Human, 1/3
//!
//! At the beginning of your upkeep, any opponent may sacrifice a creature of their choice. If no
//! one does, transform this creature.
//!
//! Malicious Invader
//! Creature — Vampire, 3/3
//!
//! Flying
//! This creature gets +2/+0 as long as an opponent controls a Human.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent controls a Human".
const OPPOSING_HUMAN: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::InnocentTraveler,
    PrintedShape::InnocentTraveler,
    &[
        Printed::InnocentTraveler.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            for_each_player(
                Players::EachOpponent,
                &may(
                    that_player(),
                    &sacrifice_chosen(that_player(), creature(), 1),
                ),
            ),
            if_then(
                Condition::Not(&Condition::Compare(
                    Amount::ThoseOf(Players::EachOpponent),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                )),
                &Effect::Transform(this()),
            ),
        ]))]),
        Printed::MaliciousInvader
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: this(),
                condition: Some(OPPOSING_HUMAN),
                modifications: &[Modification::ModifyPt(2, 0)],
            })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAVELER: &str = Card::InnocentTraveler;
    const INVADER: &str = "Malicious Invader";

    /// Innocent Traveler's ability resolves in its controller's next upkeep.
    const UPKEEP: Scenario = Scenario::new("")
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[TRAVELER])
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Swamp])
        .library(P1, &[Card::Swamp]);

    pub const SCENARIOS: &[Scenario] = &[
        UPKEEP
            .titled("no opponent sacrifices a creature, and Innocent Traveler transforms")
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                THEM.no(),
                ME.controls(INVADER, 1),
                ME.pt(INVADER, 3, 3),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        UPKEEP
            .titled("an opponent sacrifices a creature, and Innocent Traveler stays")
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                ME.controls(TRAVELER, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
