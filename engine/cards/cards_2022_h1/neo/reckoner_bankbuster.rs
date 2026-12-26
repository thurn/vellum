// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckoner Bankbuster {2}
//! Artifact — Vehicle, 4/4
//!
//! This Vehicle enters with three charge counters on it.
//! {2}, {T}, Remove a charge counter from this Vehicle: Draw a card. Then if there are no charge
//! counters on this Vehicle, create a Treasure token and a 1/1 colorless Pilot creature token with
//! "This token crews Vehicles as though its power were 2 greater."
//! Crew 3
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CREWING_PILOT, TREASURE};

/// "There are no charge counters on this Vehicle."
const OUT_OF_CHARGE: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Charge),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::ReckonerBankbuster
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            if_then(
                OUT_OF_CHARGE,
                &sequence(&[
                    create_tokens(you(), &TREASURE, 1),
                    create_tokens(you(), &CREWING_PILOT, 1),
                ]),
            ),
        ])),
        Ability::crew(3),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&TREASURE, &CREWING_PILOT]);
