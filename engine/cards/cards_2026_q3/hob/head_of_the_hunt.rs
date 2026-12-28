// Generated from the card store by `just card header`: notes go below the end marker.
//! Head of the Hunt {2}{B}{B}
//! Creature — Wolf, 4/3
//!
//! Flash
//! If a creature an opponent controls would die, exile it instead. When you do, create a 2/2 green
//! Wolf creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Head of the Hunt
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::HeadOfTheHunt
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::replacing(&Replacement::exiles_dying_then(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
            1,
        )),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&create_tokens(you(), &WOLF, 1)),
    ])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEAD: &str = Card::HeadOfTheHunt;
    const THRONE: &str = Card::RoamingThrone;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // The "when you do" ability is reflexive, so Roaming Throne's "triggers an additional
        // time" makes no second Wolf.
        Scenario::new("Head of the Hunt makes one Wolf beside a Roaming Throne that chose Wolf")
            .interaction(&[THRONE, Card::Murder])
            .battlefield(
                P0,
                &[
                    HEAD,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[GIANT])
            .hand(P0, &[THRONE, Card::Murder])
            .actions(&[
                ME.casts(THRONE),
                Resolve,
                ME.chooses_named("Wolf"),
                ME.casts(Card::Murder),
                ME.targets(GIANT),
                Resolve,
                stack(1),
                Resolve,
                stack(0),
                ME.controls(Token::WolfToken.name, 1),
            ]),
    ];
}
