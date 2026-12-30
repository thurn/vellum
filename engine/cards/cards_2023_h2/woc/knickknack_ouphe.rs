// Generated from the card store by `just card header`: notes go below the end marker.
//! Knickknack Ouphe {X}{G}
//! Creature — Ouphe, 1/1
//!
//! This creature enters with X +1/+1 counters on it.
//! When this creature enters, reveal the top X cards of your library. You may put any number of
//! Aura cards with mana value X or less from among them onto the battlefield. Then put all cards
//! revealed this way that weren't put onto the battlefield on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnickknackOuphe
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::X,
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::All(&[Filter::Subtype(Subtype::Aura), mana_value_at_most_x()]),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::Stop, Join::StopThen])
            .refers(&[(1, Reference::It)]),
    ])
    .card();
