// Generated from the card store by `just card header`: notes go below the end marker.
//! Choice of Damnations {5}{B}
//! Sorcery — Arcane
//!
//! Target opponent chooses a number. You may have that player lose that much life. If you don't,
//! that player sacrifices all but that many permanents of their choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Objects = permanents_controlled_by(&target_player(), Filter::Any);

pub static CARD: CardDef = Printed::ChoiceOfDamnations
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::ChooseValue {
                player: target_player(),
                kind: ChosenKind::ANY_NUMBER,
                among: None,
            },
            // "You may ... If you don't, ...": one of the two, chosen by you.
            Effect::OneOf(&[
                Effect::LoseLife {
                    player: target_player(),
                    amount: Amount::ChosenNumber,
                },
                Effect::SacrificeChosen {
                    player: target_player(),
                    filter: Filter::Any,
                    count: Amount::Difference(&Amount::Count(&THEIRS), &Amount::ChosenNumber),
                    distinct_types: Types::NONE,
                    other: false,
                },
            ]),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHOICE: &str = Card::ChoiceOfDamnations;
    const LANDS: &[&str] = &[Card::Swamp; 6];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Choice of Damnations makes the opponent lose the number they chose")
            .battlefield(P0, LANDS)
            .hand(P0, &[CHOICE])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(CHOICE),
                Resolve,
                THEM.chooses_number(7),
                ME.chooses_form(0),
                THEM.life(13),
                THEM.controls(Card::Forest, 3),
            ]),
        Scenario::new("Choice of Damnations leaves the opponent only the number they chose")
            .battlefield(P0, LANDS)
            .hand(P0, &[CHOICE])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(CHOICE),
                Resolve,
                THEM.chooses_number(1),
                ME.chooses_form(1),
                THEM.life(20),
                THEM.controls(Card::Forest, 1),
                ME.controls(Card::Swamp, 6),
            ]),
    ];
}
