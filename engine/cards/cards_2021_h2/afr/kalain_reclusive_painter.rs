// Generated from the card store by `just card header`: notes go below the end marker.
//! Kalain, Reclusive Painter {B}{R}
//! Legendary Creature — Human Elf Bard, 1/2
//!
//! When Kalain enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token:
//! Add one mana of any color.")
//! Other creatures you control enter with an additional +1/+1 counter on them for each mana from a
//! Treasure spent to cast them.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::KalainReclusivePainter
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[creature(), yours()]),
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: those(),
                from: Subtype::Treasure,
            }),
        )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KALAIN: &str = Card::KalainReclusivePainter;
    /// A 3/3 for {G}{W}.
    const WOLF: &str = Prop::GreenWhiteCreature;
    const TREASURE: &str = "Treasure Token";

    const TWO_TREASURES: &[Permanent] = &[Permanent::token(TREASURE), Permanent::token(TREASURE)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature cast with two Treasures enters with two more counters")
            .permanents(P0, TWO_TREASURES)
            .battlefield(P0, &[KALAIN])
            .hand(P0, &[WOLF])
            .actions(&[ME.casts(WOLF), Resolve, ME.pt(WOLF, 5, 5)]),
        Scenario::new("a creature cast with mana from lands enters as it is")
            .battlefield(P0, &[KALAIN, Card::Forest, Card::Plains])
            .hand(P0, &[WOLF])
            .actions(&[ME.casts(WOLF), Resolve, ME.pt(WOLF, 3, 3)]),
        Scenario::new("an opponent's creature gets no counter for its Treasures")
            .battlefield(P0, &[KALAIN])
            .permanents(P1, TWO_TREASURES)
            .hand(P1, &[WOLF])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[THEM.casts(WOLF), Resolve, THEM.pt(WOLF, 3, 3)]),
    ];
}
