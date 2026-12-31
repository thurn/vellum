// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyla, Shirshu Sleuth {4}{B}
//! Legendary Creature — Mole Beast, 4/5
//!
//! When Nyla enters, exile up to one target creature card from your graveyard. If you do, you lose
//! X life and create X Clue tokens, where X is that card's mana value. (A Clue token is an artifact
//! with "{2}, Sacrifice this token: Draw a card.")
//! At the beginning of your end step, if you control no Clues, return target card exiled with Nyla
//! to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

const X: Amount = Amount::ManaValue(target());
const YOUR_GRAVEYARD_CREATURE: Filter = Filter::All(&[creature(), Filter::Whose(&Players::You)]);
const NO_CLUES: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Clue),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::NylaShirshuSleuth
    .abilities(&[
        when_enters(&sequence(&[
            exile_linked(target()),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::LoseLife {
                        player: you(),
                        amount: X,
                    },
                    create_tokens_arriving(you(), &CLUE, X, Arrival::NONE),
                ]),
            ),
        ]))
        .target(&TargetSpec::graveyard_card(YOUR_GRAVEYARD_CREATURE).optional()),
        Ability::triggered(&Trigger::step(TurnStep::End, you()))
            .only_if(&NO_CLUES)
            .target(&TargetSpec::exiled_with_this(Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORNITHOPTER: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Nyla returns the card it exiled once you control no Clues")
                .interaction(&[ORNITHOPTER])
                .battlefield(P0, &[Card::Swamp; 5])
                .hand(P0, &[Card::NylaShirshuSleuth])
                .graveyard(P0, &[ORNITHOPTER])
                .actions(&[
                    ME.casts(Card::NylaShirshuSleuth),
                    Resolve,
                    ME.target_count(1),
                    Resolve,
                    ME.has(Zone::Exile, ORNITHOPTER, 1),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Hand, ORNITHOPTER, 1),
                ]),
        ];
}
