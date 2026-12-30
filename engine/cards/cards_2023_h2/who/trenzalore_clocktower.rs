// Generated from the card store by `just card header`: notes go below the end marker.
//! Trenzalore Clocktower
//! Legendary Land
//!
//! {T}: Add {U}. Put a time counter on Trenzalore Clocktower.
//! {1}{U}, {T}, Remove twelve time counters from Trenzalore Clocktower and exile it: Shuffle your
//! graveyard and hand into your library, then draw seven cards. Activate only if you control a Time
//! Lord.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROLS_A_TIME_LORD: Condition = exists(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::TimeLord),
    yours(),
])));

pub static CARD: CardDef = Printed::TrenzaloreClocktower
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Blue)),
                add_counters(this(), CounterKind::Time, 1),
            ]),
        ),
        Ability::activated(Cost::of(
            mana("{1}{U}"),
            &[
                CostPart::TAP,
                CostPart::remove_n(CounterKind::Time, 12),
                CostPart::This(CostAction::Exile),
            ],
        ))
        .only_if(&CONTROLS_A_TIME_LORD)
        .effect(&sequence(&[
            shuffle_into(
                you(),
                Objects::CardsIn {
                    players: &you(),
                    zones: &[Zone::Graveyard, Zone::Hand],
                },
            ),
            draw(you(), 7),
        ])),
    ])
    .card();
