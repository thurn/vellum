// Generated from the card store by `just card header`: notes go below the end marker.
//! Thor, Asgard's Avenger {2}{R}{R}
//! Legendary Creature — God Warrior Hero, 4/4
//!
//! Flying
//! If another source you control would deal damage to an opponent or a permanent an opponent
//! controls, it deals that much damage plus 1 instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThorAsgardsAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&damage_plus(
        &DamageMatch {
            source: Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
            to: Some(Recipients::Both(
                Players::EachOpponent,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::EachOpponent),
                },
            )),
            combat: None,
        },
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THOR: &str = Card::ThorAsgardsAvenger;
    const BOLT: &str = Card::LightningBolt;
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Thor adds 1 to Lightning Bolt targeting an opponent")
            .interaction(&[BOLT])
            .battlefield(P0, &[THOR, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
            ]),
        Scenario::new("Thor adds 1 to Shock targeting an opponent's 3/3 creature")
            .interaction(&[SHOCK])
            .battlefield(P0, &[THOR, Card::Mountain])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .hand(P0, &[SHOCK])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("Thor does not add 1 to his own combat damage")
            .battlefield(P0, &[THOR])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(THOR),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(16),
            ]),
    ];
}
