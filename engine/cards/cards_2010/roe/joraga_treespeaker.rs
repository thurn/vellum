// Generated from the card store by `just card header`: notes go below the end marker.
//! Joraga Treespeaker {G}
//! Creature — Elf Druid, 1/1
//!
//! Level up {1}{G} ({1}{G}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-4
//! 1/2
//! {T}: Add {G}{G}.
//! LEVEL 5+
//! 1/4
//! Elves you control have "{T}: Add {G}{G}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_GREEN: ManaSet = ManaSet::of(ManaColor::Green, 2);
pub static CARD: CardDef = Printed::JoragaTreespeaker
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}{G}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 4>(&[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(2)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<5>(&[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(4)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::tap_for_mana(TWO_GREEN),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Llanowar Elves makes one {G} by its own ability and two by the granted one, listed
        // after it. Golgari Signet's price can only be paid out of those two.
        Scenario::new("A granted two mana pays a signet's price and the rest of a spell")
            .interaction(&[Card::LlanowarElves, Card::GolgariSignet, Card::TrollAscetic])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::JoragaTreespeaker)
                        .counters(CounterKind::Level, 5)
                        .tapped(),
                    Permanent::new(Card::LlanowarElves),
                    Permanent::new(Card::GolgariSignet),
                ],
            )
            .hand(P0, &[Card::TrollAscetic])
            .actions(&[
                ME.casts(Card::TrollAscetic),
                ME.tapped(Card::LlanowarElves, 1),
                ME.tapped(Card::GolgariSignet, 1),
                Resolve,
                ME.controls(Card::TrollAscetic, 1),
            ]),
    ];
}
