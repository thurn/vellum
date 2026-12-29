// Generated from the card store by `just card header`: notes go below the end marker.
//! Mob Verdict {2}{R}{R}
//! Sorcery
//!
//! Secret council — Each player secretly votes for another player, then those votes are revealed.
//! For each vote an opponent received, Mob Verdict deals 2 damage to that player and each creature
//! that player controls. For each vote you received, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Mob Verdict deals 2 damage to that player and each creature that player controls."
static VERDICT: Effect = Effect::DealDamage {
    to: Recipients::Both(
        that_player(),
        permanents_controlled_by(&Players::ThatPlayer, creature()),
    ),
    amount: Amount::Fixed(2),
};

pub static CARD: CardDef = Printed::MobVerdict
    .abilities(&[Ability::spell().effect(&Effect::secret_player_vote(&VERDICT, &draw(you(), 1)))])
    .card();
