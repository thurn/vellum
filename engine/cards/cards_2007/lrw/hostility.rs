// Generated from the card store by `just card header`: notes go below the end marker.
//! Hostility {3}{R}{R}{R}
//! Creature — Elemental Incarnation, 6/6
//!
//! Haste
//! If a spell you control would deal damage to an opponent, prevent that damage. Create a 3/1 red
//! Elemental Shaman creature token with haste for each 1 damage prevented this way.
//! When Hostility is put into a graveyard from anywhere, shuffle it into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::DamageMatch;

/// "A spell you control would deal damage to an opponent."
static YOUR_SPELL_TO_AN_OPPONENT: DamageMatch = DamageMatch {
    source: Filter::All(&[Filter::InZone(Zone::Stack), Filter::Whose(&Players::You)]),
    to: Some(Recipients::Players(Players::EachOpponent)),
    combat: None,
};

/// "A 3/1 red Elemental Shaman creature token with haste."
static SHAMAN: CardDef = Token::ElementalShamanToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::Hostility
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_for_tokens(
            &YOUR_SPELL_TO_AN_OPPONENT,
            &SHAMAN,
        )),
        Ability::triggered(&Trigger::put_into_graveyard(Players::EachPlayer, None))
            .in_graveyard()
            .effect(&shuffle_into(owner_of(Objects::This), Objects::This)),
    ])
    .card()
    .creating(&[&SHAMAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOSTILITY: &str = Card::Hostility;
    const SHAMAN: &str = super::SHAMAN.name;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lightning Bolt at an opponent creates three Elemental Shamans")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[HOSTILITY, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                ME.controls(SHAMAN, 3),
                ME.token_pt(SHAMAN, 3, 1),
            ]),
        // The tokens have haste, so they attack at once.
        Scenario::new("An Elemental Shaman attacks on the turn it is created")
            .interaction(&[Card::Shock])
            .battlefield(P0, &[HOSTILITY, Card::Mountain])
            .hand(P0, &[Card::Shock])
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets_player(THEM),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SHAMAN),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(17),
            ]),
        // "To an opponent": the damage to Hostility's controller is dealt.
        Scenario::new("Flame Rift creates tokens for the opponent's damage only")
            .interaction(&[Card::FlameRift])
            .battlefield(P0, &[HOSTILITY, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::FlameRift])
            .actions(&[
                ME.casts(Card::FlameRift),
                Resolve,
                ME.life(16),
                THEM.life(20),
                ME.controls(SHAMAN, 4),
            ]),
        // Each opponent's damage counts, and all the tokens are created at once.
        Scenario::new("Flame Rift with two opponents creates eight tokens")
            .seats(3)
            .interaction(&[Card::FlameRift])
            .battlefield(P0, &[HOSTILITY, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::FlameRift])
            .actions(&[
                ME.casts(Card::FlameRift),
                Resolve,
                ME.life(16),
                THEM.life(20),
                Player(P2).life(20),
                ME.controls(SHAMAN, 8),
            ]),
        Scenario::new("The other player's spell deals its damage")
            .interaction(&[Card::LightningBolt])
            .battlefield(P1, &[HOSTILITY])
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                THEM.controls(SHAMAN, 0),
            ]),
        Scenario::new("A spell's damage to an opponent's creature is dealt")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[HOSTILITY, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                ME.controls(SHAMAN, 0),
            ]),
        // The source is Orcish Bowmasters, a permanent, and not a spell.
        Scenario::new("A triggered ability's damage to an opponent is dealt")
            .interaction(&[Card::OrcishBowmasters])
            .battlefield(P0, &[HOSTILITY, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::OrcishBowmasters])
            .actions(&[
                ME.casts(Card::OrcishBowmasters),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.controls(SHAMAN, 0),
            ]),
        // Both effects would prevent the damage, so the player it would be dealt to chooses which
        // does. The other then has no damage to prevent.
        Scenario::new("An opponent with Purity chooses to gain life rather than give tokens")
            .interaction(&[Card::LightningBolt, Card::Purity])
            .battlefield(P0, &[HOSTILITY, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P1, &[Card::Purity])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(Card::Purity),
                THEM.life(23),
                ME.controls(SHAMAN, 0),
            ]),
        Scenario::new("Damage that can't be prevented is dealt and creates nothing")
            .interaction(&[Card::LightningBolt, Card::LeylineOfPunishment])
            .battlefield(P0, &[HOSTILITY, Card::Mountain, Card::LeylineOfPunishment])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.controls(SHAMAN, 0),
            ]),
        Scenario::new("Hostility destroyed is shuffled into its owner's library")
            .interaction(&[Card::GetLost])
            .battlefield(P1, &[HOSTILITY])
            .hand(P0, &[Card::GetLost])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::GetLost),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, HOSTILITY, 0),
                THEM.has(Zone::Library, HOSTILITY, 1),
            ]),
    ];
}
