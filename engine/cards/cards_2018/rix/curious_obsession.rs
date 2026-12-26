// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Obsession {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has "Whenever this creature deals combat damage to a player,
//! you may draw a card."
//! At the beginning of your end step, if you didn't attack with a creature this turn, sacrifice
//! this Aura.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuriousObsession
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("sacrificed at end step when no creature attacked")
            .battlefield(P0, &[Card::Island, Prop::Vanilla])
            .hand(P0, &[Card::CuriousObsession])
            .actions(&[
                ME.casts(Card::CuriousObsession),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Card::CuriousObsession, 0),
                ME.has(Zone::Graveyard, Card::CuriousObsession, 1),
            ]),
        Scenario::new("stays when another creature attacked and left before end step")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Mountain,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[Card::CuriousObsession, Card::LightningBolt])
            .actions(&[
                ME.casts(Card::CuriousObsession),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 0),
                advance_to(1, TurnStep::End),
                ME.controls(Card::CuriousObsession, 1),
            ]),
    ];
}
