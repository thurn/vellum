// Generated from the card store by `just card header`: notes go below the end marker.
//! Duke Ulder Ravengard {4}{R}{W}
//! Legendary Creature — Human Noble Soldier, 5/5
//!
//! At the beginning of combat on your turn, another target creature you control gains haste and
//! myriad until end of turn. (Whenever it attacks, for each opponent other than defending player,
//! you may create a token copy that's tapped and attacking that player or a planeswalker they
//! control. Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DukeUlderRavengard
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])).other())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::myriad()])
    .card();
