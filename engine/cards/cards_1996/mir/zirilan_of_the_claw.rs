// Generated from the card store by `just card header`: notes go below the end marker.
//! Zirilan of the Claw {3}{R}{R}
//! Legendary Creature — Lizard Shaman, 3/4
//!
//! {1}{R}{R}, {T}: Search your library for a Dragon permanent card, put that card onto the
//! battlefield, then shuffle. That Dragon gains haste until end of turn. Exile it at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZirilanOfTheClaw
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}{R}"), &[CostPart::TAP])).effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Dragon),
                    Filter::Types(Types::PERMANENT),
                ]),
                Found::OntoBattlefield,
            ),
            if_then(
                Condition::OnBattlefield(those()),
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
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();
