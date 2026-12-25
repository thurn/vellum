// Generated from the card store by `just card header`: notes go below the end marker.
//! Kayla's Command {1}{W}{W}
//! Sorcery
//!
//! Choose two —
//! • Create a 2/2 colorless Construct artifact creature token.
//! • Put a +1/+1 counter on a creature you control. It gains double strike until end of turn.
//! • Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
//! • You gain 2 life and scry 2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CONSTRUCT: CardDef = Token::ConstructTokenC22.card();

pub static CARD: CardDef = Printed::KaylasCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(&create_tokens(you(), &CONSTRUCT, 1), &[]),
            Mode::new(
                &sequence(&[
                    choose(
                        you(),
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    add_counters(those(), CounterKind::PlusOne, 1),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                ]),
                &[],
            ),
            Mode::new(
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Supertypes(Supertypes::BASIC),
                        Filter::Subtype(Subtype::Plains),
                    ]),
                    Found::RevealToHand,
                ),
                &[],
            ),
            Mode::new(&sequence(&[gain_life(you(), 2), scry(you(), 2)]), &[]),
        ],
    ))])
    .card()
    .creating(&[&CONSTRUCT]);
