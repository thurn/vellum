// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon Undead {4}{B}
//! Sorcery
//!
//! You may mill three cards. Then return a creature card from your graveyard to the battlefield.
//! (To mill a card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonUndead
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(you(), &mill(you(), 3)),
        sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            return_to_battlefield(those()),
        ]),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UNDEAD: &str = Card::SummonUndead;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Summon Undead with an empty graveyard and library returns nothing")
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[SWAMP; 5])
                .hand(P0, &[UNDEAD])
                .actions(&[
                    ME.casts(UNDEAD),
                    Resolve,
                    ME.has(Zone::Graveyard, UNDEAD, 1),
                ]),
        ];
}
