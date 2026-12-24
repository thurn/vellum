// Generated from the card store by `just card header`: notes go below the end marker.
//! Lathril, Blade of the Elves {2}{B}{G}
//! Legendary Creature — Elf Noble, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever Lathril deals combat damage to a player, create that many 1/1 green Elf Warrior
//! creature tokens.
//! {T}, Tap ten untapped Elves you control: Each opponent loses 10 life and you gain 10 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lathril, Blade of the Elves
use vellum_card::cost::{Chosen, Measure};
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::LathrilBladeOfTheElves
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(you(), &ELF_WARRIOR, Amount::Carried, Arrival::NONE),
        ),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Elf),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(10),
                },
            ),
        ]))
        .effect(&sequence(&[
            lose_life(each_opponent(), 10),
            gain_life(you(), 10),
        ])),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LATHRIL: &str = Card::LathrilBladeOfTheElves;
    const ELF: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lathril is not one of the ten Elves the ability taps")
            .interaction(&[ELF])
            .hand(P0, &[Card::Plains])
            .battlefield(
                P0,
                &[LATHRIL, ELF, ELF, ELF, ELF, ELF, ELF, ELF, ELF, ELF],
            )
            .actions(&[ME.can_activate(LATHRIL, false)]),
        Scenario::new("Ten other Elves pay for Lathril's ability")
            .interaction(&[ELF])
            .hand(P0, &[Card::Plains])
            .battlefield(
                P0,
                &[LATHRIL, ELF, ELF, ELF, ELF, ELF, ELF, ELF, ELF, ELF, ELF],
            )
            .actions(&[ME.can_activate(LATHRIL, true)]),
    ];
}
