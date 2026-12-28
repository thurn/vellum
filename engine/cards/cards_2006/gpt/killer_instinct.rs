// Generated from the card store by `just card header`: notes go below the end marker.
//! Killer Instinct {4}{R}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, reveal the top card of your library. If it's a creature card,
//! put it onto the battlefield. That creature gains haste until end of turn. Sacrifice it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP: Objects = top_of_library(&Players::You, 1);

static ONTO: PutOnto = onto_battlefield_under(those(), Players::You);

pub static CARD: CardDef = Printed::KillerInstinct
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            reveal(TOP),
            if_then(
                Condition::Is(those(), creature()),
                &sequence(&[
                    put_onto_battlefield(&ONTO),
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
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
