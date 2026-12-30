// Generated from the card store by `just card header`: notes go below the end marker.
//! Banshee of the Dread Choir {3}{B}{B}
//! Creature — Spirit, 4/4
//!
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
//! Whenever this creature deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BansheeOfTheDreadChoir
    .abilities(&[
        Ability::myriad(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BANSHEE: &str = Card::BansheeOfTheDreadChoir;
    const ISLAND: &str = Card::Island;
    const SWAMP: &str = Card::Swamp;

    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .battlefield(P0, &[BANSHEE])
        .hand(P1, &[ISLAND, SWAMP])
        .hand(P2, &[ISLAND, SWAMP]);

    const AT_THEM: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("The myriad token's combat damage makes its player discard a card of their choice")
            .actions(&[
                ME.attacks_with(BANSHEE),
                AT_THEM,
                Resolve,
                ME.yes(),
                ME.chooses(DecisionKind::TriggerOrder, BANSHEE),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                Player(P2).picks(SWAMP),
                Resolve,
                THEM.picks(ISLAND),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, ISLAND, 1),
                Player(P2).has(Zone::Graveyard, SWAMP, 1),
                THEM.life(16),
                Player(P2).life(16),
                ME.controls(BANSHEE, 1),
            ]),
        POD.titled("Without the myriad token only the defending player discards")
            .actions(&[
                ME.attacks_with(BANSHEE),
                AT_THEM,
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.picks(SWAMP),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, SWAMP, 1),
                Player(P2).has_cards(Zone::Hand, 2),
                Player(P2).life(20),
            ]),
    ];
}
