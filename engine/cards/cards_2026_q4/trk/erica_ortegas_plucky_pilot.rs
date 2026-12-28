// Generated from the card store by `just card header`: notes go below the end marker.
//! Erica Ortegas, Plucky Pilot {3}{R}
//! Legendary Creature — Human Pilot, 3/3
//!
//! Haste
//! Whenever Erica Ortegas becomes tapped, you may put a land card from your hand onto the
//! battlefield. If you do, return a land you control to its owner's hand at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EricaOrtegasPluckyPilot
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            if_then(Condition::Did, &delay(1)),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ERICA: &str = Card::EricaOrtegasPluckyPilot;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the land put in as she attacks goes back at the end step")
                .battlefield(P0, &[ERICA])
                .hand(P0, &[Card::Mountain])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(ERICA),
                    advance_to(1, TurnStep::DeclareAttackers),
                    Resolve,
                    ME.picks_up_to(Card::Mountain),
                    ME.controls(Card::Mountain, 1),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls(Card::Mountain, 0),
                    ME.has(Zone::Hand, Card::Mountain, 1),
                ]),
        ];
}
