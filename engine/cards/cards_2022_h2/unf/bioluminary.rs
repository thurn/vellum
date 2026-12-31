// Generated from the card store by `just card header`: notes go below the end marker.
//! Bioluminary {2}{U}
//! Creature — Merfolk Performer, 1/3
//!
//! Whenever Bioluminary deals combat damage to a player, you get {TK}{TK}, then you may put a
//! sticker on a nonland permanent you own.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bioluminary
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 2),
            may_put_sticker(nonland_permanent_you_own()),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("combat damage to the opponent gives two tickets")
                .battlefield(P0, &[Card::Bioluminary])
                .actions(&[
                    ME.attacks_with(Card::Bioluminary),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(19),
                    ME.player_counters(CounterKind::Ticket, 2),
                ]),
        ];
}
