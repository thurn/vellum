// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilfred Mott {3}{W}
//! Legendary Creature — Human Soldier, 2/4
//!
//! Look to the Stars — At the beginning of your upkeep, put a time counter on Wilfred Mott. Then
//! look at the top X cards of your library, where X is the number of time counters on Wilfred Mott.
//! You may put a nonland permanent card with mana value 3 or less from among them onto the
//! battlefield. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread baadd9f1dc4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WilfredMott
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Time, 1),
                dig_looking(
                    you(),
                    Amount::Counters(Objects::This, CounterKind::Time),
                    Taken::Choose(&Choose {
                        count: 1,
                        up_to: true,
                        filter: Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::All(&[
                                Filter::Not(&Filter::Types(Types::LAND)),
                                mana_value_at_most(3),
                            ]),
                        ]),
                        to: PutTo::Battlefield { tapped: false },
                        different: None,
                    }),
                    LibraryRest::Bottom(LibraryOrder::Random),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen, Join::Stop, Join::Stop])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Look to the Stars")])
    .card();
