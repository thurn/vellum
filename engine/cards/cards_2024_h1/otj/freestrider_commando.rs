// Generated from the card store by `just card header`: notes go below the end marker.
//! Freestrider Commando {2}{G}
//! Creature — Centaur Mercenary, 3/3
//!
//! This creature enters with two +1/+1 counters on it if it wasn't cast or no mana was spent to
//! cast it.
//! Plot {3}{G} (You may pay {3}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreestriderCommando
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        Ability::plot(mana("{3}{G}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COMMANDO: &str = Card::FreestriderCommando;
    const CLONE: &str = Card::Clone;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Clone cast with mana enters as Freestrider Commando without counters")
                .interaction(&[CLONE])
                .hand(P0, &[CLONE])
                .battlefield(P0, &[Card::Island; 4])
                .battlefield(P1, &[COMMANDO])
                .actions(&[
                    ME.casts(CLONE),
                    Resolve,
                    ME.picks_up_to(COMMANDO),
                    ME.controls(COMMANDO, 1),
                    ME.counters(COMMANDO, CounterKind::PlusOne, 0),
                    ME.pt(COMMANDO, 3, 3),
                ]),
        ];
}
