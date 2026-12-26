// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos, the Showstopper {4}{B}{R}
//! Legendary Creature — Demon, 6/6
//!
//! Flying, trample
//! When Rakdos enters, flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy
//! each creature whose coin comes up tails.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_OF_RAKDOS: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::AnyOf(&[
        Filter::Subtype(Subtype::Demon),
        Filter::Subtype(Subtype::Devil),
        Filter::Subtype(Subtype::Imp),
    ])),
]);

pub static CARD: CardDef = Printed::RakdosTheShowstopper
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
        Effect::Choice(ChoiceEffect::FlipCoinForEach {
            among: permanents(NOT_OF_RAKDOS),
        }),
        destroy(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Edgar makes the first coins of each turn come up heads: all those flipped at once.
        Scenario::new("Rakdos destroys nothing when its coins all come up heads")
            .interaction(&[Card::EdgarKingOfFigaro])
            .hand(P0, &[Card::RakdosTheShowstopper])
            .battlefield(
                P0,
                &[
                    Card::EdgarKingOfFigaro,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(Card::RakdosTheShowstopper),
                Resolve,
                Resolve,
                THEM.controls(Prop::Vanilla, 2),
                ME.controls(Card::EdgarKingOfFigaro, 1),
            ]),
    ];
}
