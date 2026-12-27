// Generated from the card store by `just card header`: notes go below the end marker.
//! Dichotomancy {7}{U}{U}
//! Sorcery
//!
//! For each tapped nonland permanent target opponent controls, search that player's library for a
//! card with the same name as that permanent. Put those cards onto the battlefield under your
//! control, then that player shuffles.
//! Suspend 3—{1}{U}{U} (Rather than cast this card from your hand, you may pay {1}{U}{U} and exile
//! it with three time counters on it. At the beginning of your upkeep, remove a time counter. When
//! the last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Found;

/// "With the same name as that permanent."
const SAME_NAME: Filter = Filter::SameNameAs(&Objects::Each);

pub static CARD: CardDef = Printed::Dichotomancy
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                for_each_object(
                    permanents_controlled_by(
                        &target_player(),
                        Filter::All(&[Filter::Tapped, nonland()]),
                    ),
                    &Effect::SearchZones {
                        searcher: you(),
                        owner: &target_player(),
                        zones: &[Zone::Library],
                        filter: SAME_NAME,
                        count: Amount::Fixed(1),
                        found: Found::KeepWithoutShuffle,
                        either: false,
                    },
                ),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
                shuffle(target_player()),
            ])),
        Ability::suspend(3, mana("{1}{U}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DICHOTOMANCY: &str = Card::Dichotomancy;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two tapped creatures with one name find two different cards")
                .hand(P0, &[DICHOTOMANCY])
                .battlefield(P0, &[Card::Island; 9])
                .permanents(
                    P1,
                    &[
                        Permanent::new(BEARS).tapped(),
                        Permanent::new(BEARS).tapped(),
                        Permanent::new(GIANT),
                    ],
                )
                .library(P1, &[BEARS, BEARS, BEARS, GIANT, Card::Island])
                .actions(&[
                    ME.casts(DICHOTOMANCY),
                    Resolve,
                    ME.picks_up_to(BEARS),
                    ME.picks_up_to(BEARS),
                    ME.controls(BEARS, 2),
                    THEM.controls(BEARS, 2),
                ]),
        ];
}
