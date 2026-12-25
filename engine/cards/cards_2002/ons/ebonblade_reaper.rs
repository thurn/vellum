// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebonblade Reaper {2}{B}
//! Creature — Human Cleric, 1/1
//!
//! Whenever this creature attacks, you lose half your life, rounded up.
//! Whenever this creature deals combat damage to a player, that player loses half their life,
//! rounded up.
//! Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 9b4644ba91e0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonbladeReaper
    .abilities(&[
        whenever_attacks(&Effect::LoseLife {
            player: you(),
            amount: Amount::Half {
                of: &Amount::Life(Players::You),
                round_up: true,
            },
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: true,
            },
        }),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{B}{B}")))])
    .card();
