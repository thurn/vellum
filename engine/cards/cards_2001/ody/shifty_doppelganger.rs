// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifty Doppelganger {2}{U}
//! Creature — Shapeshifter, 1/1
//!
//! {3}{U}, Exile this creature: You may put a creature card from your hand onto the battlefield. If
//! you do, that creature gains haste until end of turn. At the beginning of the next end step,
//! sacrifice that creature. If you do, return this card to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftyDoppelganger
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{3}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            if_then(
                if_you_do(),
                &sequence(&[
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                sacrifice(carried_objects_you_control()),
                if_then(
                    if_you_do(),
                    &put_onto_battlefield(&onto_battlefield_under(
                        Objects::ThisIn(Zone::Exile),
                        you(),
                    )),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIFTY: &str = Card::ShiftyDoppelganger;
    const CREATURE: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A stolen Shifty Doppelganger returns under the activator's control")
                .interaction(&[Card::ActOfTreason])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::ActOfTreason, CREATURE])
                .battlefield(P1, &[SHIFTY])
                .actions(&[
                    ME.casts(Card::ActOfTreason),
                    Resolve,
                    ME.activates(SHIFTY, 0),
                    Resolve,
                    ME.picks_up_to(CREATURE),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Graveyard, CREATURE, 1),
                    ME.controls(SHIFTY, 1),
                    THEM.controls(SHIFTY, 0),
                ]),
        ];
}
