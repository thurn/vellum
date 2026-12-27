// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Pharaoh {2}{B}{B}{B}
//! Creature — Zombie, 5/4
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever combat damage is dealt to you or a planeswalker you control, if this card is in your
//! graveyard, destroy target attacking creature, then put this card on top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulPharaoh
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::player_or_planeswalker_dealt_damage(
            Players::You,
            true,
        ))
        .in_graveyard()
        .only_if(&exists(&this_card_in_graveyard()))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            put_into_library(this_card_in_graveyard(), LibraryPosition::Top),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHARAOH: &str = Card::VengefulPharaoh;
    const BEAR: &str = Prop::GreenCreature;
    const WALKER: &str = Prop::Planeswalker;
    const BOLT: &str = Card::LightningBolt;
    const CRYPT: &str = Card::TormodsCrypt;
    const BASE: Scenario = Scenario::new("")
        .at(2, P1, TurnStep::PrecombatMain)
        .graveyard(P0, &[PHARAOH])
        .battlefield(P1, &[BEAR]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Vengeful Pharaoh destroys the attacker that damaged you")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEAR),
                advance_to(2, TurnStep::CombatDamage),
                Resolve,
                THEM.has(Zone::Graveyard, BEAR, 1),
                ME.library_top(&[PHARAOH]),
                ME.life(18),
            ]),
        BASE.titled("Vengeful Pharaoh triggers on combat damage to your planeswalker")
            .battlefield(P0, &[WALKER])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEAR),
                THEM.chooses(DecisionKind::AttackTarget, WALKER),
                advance_to(2, TurnStep::CombatDamage),
                Resolve,
                THEM.has(Zone::Graveyard, BEAR, 1),
                ME.library_top(&[PHARAOH]),
            ]),
        BASE.titled("Vengeful Pharaoh ignores noncombat damage")
            .interaction(&[BOLT])
            .battlefield(P1, &[BEAR, Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
                ME.has(Zone::Graveyard, PHARAOH, 1),
            ]),
        BASE.titled("Vengeful Pharaoh does nothing once it has left your graveyard")
            .interaction(&[CRYPT])
            .battlefield(P1, &[BEAR, CRYPT])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEAR),
                advance_to(2, TurnStep::CombatDamage),
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                THEM.controls(BEAR, 1),
                ME.has(Zone::Exile, PHARAOH, 1),
            ]),
    ];
}
