// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Skirmisher {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! At the beginning of each combat, choose first strike, vigilance, or lifelink. Creatures you
//! control gain that ability until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicSkirmisher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachPlayer,
    ))
    .effect(&modify_by_choice(
        permanents(Filter::All(&[creature(), yours()])),
        &[
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
            Modification::AddKeywords(Keywords::VIGILANCE),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::AngelicSkirmisher;
    const BEARS: &str = Card::BalduvianBears;
    const LIFELINK: u8 = Keywords::LIFELINK.0.trailing_zeros() as u8;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Angelic Skirmisher gives an attacking Balduvian Bears lifelink")
                .interaction(&[BEARS])
                .battlefield(P0, &[CARD, BEARS])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    Resolve,
                    ME.chooses_number(LIFELINK),
                    ME.attacks_with(BEARS),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::EndOfCombat),
                    ME.life(22),
                    THEM.life(18),
                ]),
        ];
}
