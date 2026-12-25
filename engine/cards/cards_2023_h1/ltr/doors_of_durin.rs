// Generated from the card store by `just card header`: notes go below the end marker.
//! Doors of Durin {3}{R}{G}
//! Legendary Artifact
//!
//! Whenever you attack, scry 2, then you may reveal the top card of your library. If a creature
//! card is revealed this way, put it onto the battlefield tapped and attacking. Until your next
//! turn, it gains trample if you control a Dwarf and hexproof if you control an Elf.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;
const REVEALED: Condition = Condition::Is(those(), Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::DoorsOfDurin
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            scry(you(), 2),
            may(you(), &reveal(top_of_library(&you(), 1))),
            if_then(
                REVEALED,
                &sequence(&[
                    put_onto_battlefield(&PutOnto {
                        tapped: true,
                        under: Some(Players::You),
                        attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                        ..onto_battlefield(those())
                    }),
                    if_then(
                        exists(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Dwarf),
                            Filter::Whose(&Players::You),
                        ]))),
                        &modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::TRAMPLE)],
                            Duration::UntilYourNextTurn,
                        ),
                    ),
                    if_then(
                        exists(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Elf),
                            Filter::Whose(&Players::You),
                        ]))),
                        &modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HEXPROOF)],
                            Duration::UntilYourNextTurn,
                        ),
                    ),
                ]),
            ),
        ])),
    ])
    .card();
