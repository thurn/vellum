// Generated from the card store by `just card header`: notes go below the end marker.
//! Primaris Chaplain {2}{W}{B}
//! Creature — Astartes Cleric, 3/3
//!
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! Rosarius — Whenever this creature attacks, it gains indestructible until end of turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimarisChaplain
    .abilities(&[
        Ability::battle_cry(),
        whenever_attacks(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(1, "Rosarius")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAPLAIN: &str = Card::PrimarisChaplain;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Primaris Chaplain's battle cry pumps the other attacker and not itself")
                .battlefield(P0, &[CHAPLAIN, Prop::Vanilla])
                .actions(&[
                    ME.attacks_with(CHAPLAIN),
                    ME.attacks_with(Prop::Vanilla),
                    Action::order_trigger(P0, CHAPLAIN, 0),
                    Resolve,
                    Resolve,
                    ME.pt(CHAPLAIN, 3, 3),
                    ME.pt(Prop::Vanilla, 3, 1),
                ]),
        ];
}
