// Generated from the card store by `just card header`: notes go below the end marker.
//! Incarnation Technique {4}{B}
//! Sorcery
//!
//! Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also
//! copy it.)
//! Mill five cards, then return a creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncarnationTechnique
    .abilities(&[
        Ability::DEMONSTRATE,
        Ability::spell().effect(&sequence(&[
            mill(you(), 5),
            sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                return_to_battlefield(those()),
            ]),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("Incarnation Technique returns Emrakul when demonstrate is declined, and Cosi's Trickster sees the shuffle")
    .interaction(&[Card::CosisTrickster, Card::EmrakulTheAeonsTorn])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
    .hand(P0, &[Card::IncarnationTechnique])
    .library(P0, &[Card::EmrakulTheAeonsTorn, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island, Card::Island])
    .battlefield(P1, &[Card::CosisTrickster])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, Card::IncarnationTechnique),
        Action::answer(P0, DecisionKind::YesNo, Pick::No),
        Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
        Action::AdvanceTo { turn: 1, step: TurnStep::EndOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: Card::EmrakulTheAeonsTorn, count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: None, count: 0 }),
        Action::assert(Assertion::Counters { player: P1, card: Card::CosisTrickster, kind: CounterKind::PlusOne, count: 1 }),
    ]),
];
}
