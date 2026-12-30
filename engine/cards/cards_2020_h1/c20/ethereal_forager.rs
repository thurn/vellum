// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Forager {4}{U}{U}
//! Creature — Elemental Whale, 3/3
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Flying
//! Whenever this creature attacks, you may return an instant or sorcery card exiled with this
//! creature to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = exiled_with_this();

pub static CARD: CardDef = Printed::EtherealForager
    .keywords(Keywords::DELVE.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        may_choose(
            you(),
            matching(&EXILED, instant_or_sorcery()),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORAGER: &str = Card::EtherealForager;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ethereal Forager returns only a card that its own delve exiled")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[FORAGER])
                .graveyard(P0, &[Prop::Instant])
                .exile(P0, &[Prop::Sorcery])
                .library(P0, &[Card::Island, Card::Island])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.casts(FORAGER),
                    Resolve,
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(FORAGER),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Hand, Prop::Instant, 1),
                    ME.has(Zone::Exile, Prop::Sorcery, 1),
                ]),
        ];
}
