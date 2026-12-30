// Generated from the card store by `just card header`: notes go below the end marker.
//! Buster Sword {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+2.
//! Whenever equipped creature deals combat damage to a player, draw a card, then you may cast a
//! spell from your hand with mana value less than or equal to that damage without paying its mana
//! cost.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BusterSword
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 2)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::AttachedTo,
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &const {
                    CastTerms::FREE.spells(
                        const {
                            &Filter::stat(
                                Stat::ManaValue,
                                Comparison::AtMost,
                                StatValue::Amount(&Amount::Carried),
                            )
                        },
                    )
                },
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWORD: &str = Card::BusterSword;

    pub const SCENARIOS: &[Scenario] = &[
        // The equipped 2/1 deals 5 damage. The draw comes first, and "that damage" is still 5
        // when the spell is chosen: the 2/1 in hand may be cast.
        Scenario::new("Buster Sword casts a spell after drawing")
            .battlefield(P0, &[SWORD, Prop::Vanilla, Card::Plains, Card::Plains])
            .hand(P0, &[Prop::Vanilla])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(SWORD, 2),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(15),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 2),
            ]),
    ];
}
