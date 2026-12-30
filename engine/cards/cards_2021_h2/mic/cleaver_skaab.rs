// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleaver Skaab {3}{U}
//! Creature — Zombie Horror, 2/4
//!
//! {3}, {T}, Sacrifice another Zombie: Create two tokens that are copies of the sacrificed
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleaverSkaab
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Subtype(Subtype::Zombie)),
        ],
    ))
    .effect(&create_copies_arriving(
        you(),
        Objects::Paid(CostAction::Sacrifice),
        Amount::Fixed(2),
        None,
        &Arrival::NONE,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKAAB: &str = Card::CleaverSkaab;
    const CORPSE: &str = Card::WalkingCorpse;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Cleaver Skaab makes two copies of the Zombie it sacrificed")
                .battlefield(
                    P0,
                    &[SKAAB, CORPSE, Card::Island, Card::Island, Card::Island],
                )
                .actions(&[
                    ME.activates(SKAAB, 0),
                    Resolve,
                    ME.controls(CORPSE, 2),
                    ME.has(Zone::Graveyard, CORPSE, 1),
                ]),
        ];
}
