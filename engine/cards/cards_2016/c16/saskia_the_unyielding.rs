// Generated from the card store by `just card header`: notes go below the end marker.
//! Saskia the Unyielding {B}{R}{G}{W}
//! Legendary Creature — Human Soldier, 3/4
//!
//! Vigilance, haste
//! As Saskia enters, choose a player.
//! Whenever a creature you control deals combat damage to a player, it deals that much damage to
//! the chosen player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_HITS_A_PLAYER: Trigger = Trigger::deals_damage(
    vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
    vellum_card::Dealing::Combat,
    vellum_card::DealtTo::Player,
);

pub static CARD: CardDef = Printed::SaskiaTheUnyielding
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Player)),
        Ability::triggered(&YOUR_CREATURE_HITS_A_PLAYER).effect(&Effect::Damage(
            DamageInstruction::DealDamageFrom {
                from: Objects::TriggeredOn,
                to: &Recipients::Players(Players::Chosen),
                amount: Amount::Carried,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SASKIA: &str = Card::SaskiaTheUnyielding;

    const fn cast_saskia(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[Card::Swamp, Card::Mountain, Card::Forest, Card::Plains],
            )
            .hand(P0, &[SASKIA])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The chosen player may be the one the combat damage was dealt to.
        cast_saskia("Saskia deals the damage again to the chosen player it attacked").actions(&[
            ME.casts(SASKIA),
            Resolve,
            ME.chooses_player(THEM),
            ME.attacks_with(SASKIA),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(14),
            stack(0),
        ]),
        cast_saskia("Saskia deals the damage to a player it did not attack").actions(&[
            ME.casts(SASKIA),
            Resolve,
            ME.chooses_player(ME),
            ME.attacks_with(SASKIA),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(17),
            ME.life(17),
        ]),
    ];
}
