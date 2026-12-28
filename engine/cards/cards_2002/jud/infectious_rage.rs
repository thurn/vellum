// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Rage {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/-1.
//! When enchanted creature dies, choose a creature at random this Aura can enchant. Return this
//! card to the battlefield attached to that creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURNING: Objects = this_card_in_graveyard();

/// "A creature at random this Aura can enchant".
const HOSTS: Objects = Objects::Matching(
    &permanents(Filter::Types(Types::CREATURE)),
    Filter::EnchantableByAll(&RETURNING),
);

pub static CARD: CardDef = Printed::InfectiousRage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, -1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            choose_at_random(HOSTS),
            put_onto_attached(
                &onto_battlefield_under(this_card_in_graveyard(), you()),
                &Filter::OneOf(&Objects::Those),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Infectious Rage returns attached to another creature after its host dies",
    )
    .hand(P0, &[Card::InfectiousRage])
    .battlefield(
        P0,
        &[
            Prop::Vanilla,
            Prop::GreenCreature,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .actions(&[
        ME.casts(Card::InfectiousRage),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        Resolve,
        ME.controls(Card::InfectiousRage, 1),
        ME.pt(Prop::GreenCreature, 4, 1),
    ])];
}
