// Generated from the card store by `just card header`: notes go below the end marker.
//! Runed Halo {W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a card name.
//! You have protection from the chosen card name. (You can't be targeted, dealt damage, or
//! enchanted by anything with that name.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunedHalo
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayerProtection(Protection::ChosenName),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HALO: &str = Card::RunedHalo;
    const BOLT: &str = Card::LightningBolt;
    const RIFT: &str = Card::FlameRift;
    const GIANT: &str = Card::BonecrusherGiant;
    const EPICURE: &str = Card::VoldarenEpicure;
    const BEARS: &str = Card::GrizzlyBears;

    const fn opening(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Plains; 2])
            .hand(P0, &[HALO])
            .battlefield(P1, &[Card::Mountain; 3])
            .library(P1, &[Card::Mountain; 2])
    }

    pub const SCENARIOS: &[Scenario] = &[
        opening("Lightning Bolt can target your creature and the opponent")
            .interaction(&[BOLT])
            .permanents(P0, &[Permanent::new(BEARS).sick()])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(HALO),
                Resolve,
                ME.names(BOLT),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BOLT),
                THEM.deciding(DecisionKind::Target, 2),
                THEM.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("a sacrificed copy still has the chosen name when its trigger resolves")
            .interaction(&[EPICURE, Card::Clone, Card::VillageRites])
            .battlefield(P0, &[Card::Plains; 2])
            .permanents(P0, &[Permanent::new(EPICURE).sick()])
            .hand(P0, &[HALO])
            .battlefield(P1, &[Card::Island; 4])
            .permanents(P1, &[Permanent::new(Card::Swamp)])
            .hand(P1, &[Card::Clone, Card::VillageRites])
            .library(P1, &[Card::Swamp; 4])
            .actions(&[
                ME.casts(HALO),
                Resolve,
                ME.names(EPICURE),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::Clone),
                Resolve,
                THEM.picks_up_to(EPICURE),
                THEM.casts(Card::VillageRites),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Clone, 1),
                Resolve,
                ME.life(20),
            ]),
        opening("naming Stomp keeps the Adventure from targeting you")
            .interaction(&[GIANT])
            .permanents(P0, &[Permanent::new(BEARS).sick()])
            .hand(P1, &[GIANT])
            .actions(&[
                ME.casts(HALO),
                Resolve,
                ME.names("Stomp"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts_face(GIANT, FaceIx::BACK),
                THEM.deciding(DecisionKind::Target, 2),
                THEM.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        opening("only the opponent takes damage from Flame Rift and Lightning Bolt still hits you")
            .interaction(&[RIFT, BOLT])
            .hand(P1, &[RIFT, BOLT])
            .actions(&[
                ME.casts(HALO),
                Resolve,
                ME.names(RIFT),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(RIFT),
                Resolve,
                ME.life(20),
                THEM.life(16),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
    ];
}
