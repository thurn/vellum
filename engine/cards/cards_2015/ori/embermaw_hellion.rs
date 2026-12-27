// Generated from the card store by `just card header`: notes go below the end marker.
//! Embermaw Hellion {3}{R}{R}
//! Creature — Hellion, 4/5
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! If another red source you control would deal damage to a permanent or player, it deals that much
//! damage plus 1 to that permanent or player instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmbermawHellion
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&damage_plus(
        &DamageMatch {
            source: Filter::All(&[
                Filter::Colors(Colors::RED),
                yours(),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
            to: None,
            combat: None,
        },
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HELLION: &str = Card::EmbermawHellion;
    const BOLT: &str = Card::LightningBolt;
    const BLAZE: &str = Card::Blaze;
    const MURDER: &str = Card::Murder;
    const MOUNTAIN: &str = Card::Mountain;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // Another red source you control deals +1 noncombat damage, while Embermaw Hellion's own
        // combat damage is not increased.
        Scenario::new("Embermaw Hellion boosts Lightning Bolt but not its own combat damage")
            .interaction(&[BOLT])
            .battlefield(P0, &[HELLION, MOUNTAIN])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HELLION),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(12),
            ]),
        // Two copies add +2 to Lightning Bolt and +1 to each Hellion's own combat damage.
        Scenario::new("two Embermaw Hellions add 2 to Bolt and 1 to each other")
            .interaction(&[BOLT])
            .battlefield(P0, &[HELLION, HELLION, MOUNTAIN])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(15),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HELLION),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(10),
            ]),
        // Once Embermaw Hellion leaves the battlefield, the replacement no longer applies.
        Scenario::new("Embermaw Hellion stops adding damage after it dies")
            .interaction(&[BOLT, MURDER])
            .battlefield(P0, &[HELLION, MOUNTAIN])
            .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
            .hand(P0, &[BOLT])
            .hand(P1, &[MURDER])
            .actions(&[
                ME.passes(),
                THEM.casts(MURDER),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        // A red source that would deal 0 damage deals no damage at all, so +1 does not apply.
        Scenario::new("Embermaw Hellion does not add damage when Blaze has X = 0")
            .interaction(&[BLAZE])
            .battlefield(P0, &[HELLION, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[BLAZE])
            .actions(&[
                ME.casts(BLAZE),
                ME.x(0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
            ]),
    ];
}
