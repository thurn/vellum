// Generated from the card store by `just card header`: notes go below the end marker.
//! Charnel Serenade {4}{B}{B}
//! Sorcery
//!
//! Surveil 3, then return a creature card from your graveyard to the battlefield with a finality
//! counter on it. Exile Charnel Serenade with three time counters on it.
//! Suspend 3—{2}{B} (Rather than cast this card from your hand, you may pay {2}{B} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::CharnelSerenade
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            surveil(you(), 3),
            sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                    ..onto_battlefield(those())
                }),
            ]),
            exile(this()),
            add_counters(those(), CounterKind::Time, 3),
        ])),
        Ability::suspend(3, mana("{2}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
