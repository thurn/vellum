// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcade Gannon {2}{W}{U}
//! Legendary Creature — Human Doctor, 2/3
//!
//! {T}: Draw a card, then discard a card. Put a quest counter on Arcade Gannon.
//! For Auld Lang Syne — Once during each of your turns, you may cast an artifact or Human spell
//! from your graveyard with mana value less than or equal to the number of quest counters on Arcade
//! Gannon.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An artifact or Human spell from your graveyard with mana value less than or equal to the
/// number of quest counters on" this.
const QUESTED: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Subtype(Subtype::Human),
    ]),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Counters(this(), CounterKind::Quest)),
    ),
]);

pub static CARD: CardDef = Printed::ArcadeGannon
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            add_counters(this(), CounterKind::Quest, 1),
        ])),
        Ability::cast_from_graveyard_each_turn(&QUESTED),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .flavor_words(&[FlavorWord::new(1, "For Auld Lang Syne")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCADE: &str = Card::ArcadeGannon;
    const STONE: &str = Card::MindStone;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Arcade Gannon casts an artifact with mana value up to its quest counters")
            .battlefield(P0, &[Card::Island, Card::Island])
            .permanents(
                P0,
                &[Permanent::new(ARCADE).counters(CounterKind::Quest, 2)],
            )
            .interaction(&[STONE])
            .graveyard(P0, &[STONE])
            .actions(&[ME.casts(STONE), Resolve, ME.controls(STONE, 1)]),
        Scenario::new("an Ornithopter costs no mana and needs no quest counter")
            .battlefield(P0, &[ARCADE])
            .graveyard(P0, &[Card::Ornithopter])
            .actions(&[
                ME.casts(Card::Ornithopter),
                Resolve,
                ME.controls(Card::Ornithopter, 1),
            ]),
    ];
}
