// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormented Thoughts {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Target player discards a number of cards equal to the sacrificed creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TormentedThoughts
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THOUGHTS: &str = Card::TormentedThoughts;
    const STRENGTH: &str = Card::UnholyStrength;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // Unholy Strength gives +2/+1, and is gone with the creature before the spell resolves.
        Scenario::new("Tormented Thoughts counts the power the sacrificed creature last had")
            .interaction(&[STRENGTH])
            .hand(P0, &[STRENGTH, THOUGHTS])
            .hand(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, Prop::Vanilla])
            .battlefield(P0, &[Prop::Vanilla, SWAMP, SWAMP, SWAMP, SWAMP])
            .actions(&[
                ME.casts(STRENGTH),
                Resolve,
                ME.casts(THOUGHTS),
                ME.targets_player(THEM),
                Resolve,
                // The player who discards chooses the cards.
                THEM.picks(SWAMP),
                THEM.picks(SWAMP),
                THEM.picks(SWAMP),
                THEM.picks(SWAMP),
                THEM.has(Zone::Graveyard, SWAMP, 4),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        Scenario::new("Tormented Thoughts discards a hand smaller than the sacrificed power")
            .hand(P0, &[THOUGHTS])
            .hand(P1, &[SWAMP])
            .battlefield(P0, &[Prop::Vanilla, SWAMP, SWAMP, SWAMP])
            .actions(&[
                ME.casts(THOUGHTS),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Graveyard, SWAMP, 1),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("In a game of three only the target of Tormented Thoughts discards")
            .seats(3)
            .hand(P0, &[THOUGHTS])
            .hand(P1, &[SWAMP, SWAMP, SWAMP])
            .hand(P2, &[SWAMP, SWAMP, Prop::Vanilla])
            .battlefield(P0, &[Prop::Vanilla, SWAMP, SWAMP, SWAMP])
            .actions(&[
                ME.casts(THOUGHTS),
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).picks(SWAMP),
                Player(P2).picks(SWAMP),
                Player(P2).has(Zone::Hand, Prop::Vanilla, 1),
                Player(P2).has(Zone::Graveyard, SWAMP, 2),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
    ];
}
