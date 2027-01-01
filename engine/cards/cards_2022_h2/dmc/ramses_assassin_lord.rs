// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramses, Assassin Lord {2}{U}{B}
//! Legendary Creature — Human Assassin, 4/4
//!
//! Deathtouch
//! Other Assassins you control get +1/+1.
//! Whenever a player loses the game, if they were attacked this turn by an Assassin you controlled,
//! you win the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ASSASSIN: Filter = Filter::Subtype(Subtype::Assassin);

/// "If they were attacked this turn by an Assassin you controlled".
const ATTACKED_BY_ASSASSIN: Condition = Condition::AttackedPlayerThisTurnWith {
    attacker: Players::You,
    filter: &ASSASSIN,
    defender: Players::ThatPlayer,
};

pub static CARD: CardDef = Printed::RamsesAssassinLord
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                ASSASSIN,
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::player_loses(Players::EachPlayer))
            .only_if(&ATTACKED_BY_ASSASSIN)
            .effect(&Effect::Turn(TurnEffect::WinGame(you()))),
    ])
    .card();
