// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid of the Emerald Grove {3}{G}
//! Creature — Dwarf Druid, 2/2
//!
//! When this creature enters, search your library for up to two basic land cards and reveal them,
//! then roll a d20.
//! 9 or less | Put those cards into your hand, then shuffle.
//! 10—19 | Put one of those cards onto the battlefield tapped and the other into your hand, then
//! shuffle.
//! 20+ | Put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Those cards": the ones the search revealed.
const REVEALED: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::DruidOfTheEmeraldGrove
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::KeepWithoutShuffle,
        },
        reveal(those()),
        Effect::roll_d(
            20,
            &[
                row(1, 9, &[return_to_hand(REVEALED), shuffle(you())]),
                row(
                    10,
                    19,
                    &[
                        choose(you(), REVEALED, Prompt::new(Purpose::Choose).most(1)),
                        put_onto_battlefield(&PutOnto {
                            tapped: true,
                            ..onto_battlefield(those())
                        }),
                        return_to_hand(matching(&REVEALED, Filter::InZone(Zone::Library))),
                        shuffle(you()),
                    ],
                ),
                row_up(
                    20,
                    &[
                        put_onto_battlefield(&PutOnto {
                            tapped: true,
                            ..onto_battlefield(REVEALED)
                        }),
                        shuffle(you()),
                    ],
                ),
            ],
        ),
    ]))])
    .card();
