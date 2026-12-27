// Generated from the card store by `just card header`: notes go below the end marker.
//! Reins of the Vinesteed {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! When enchanted creature dies, you may return this card from your graveyard to the battlefield
//! attached to a creature that shares a creature type with that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReinsOfTheVinesteed
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&may(
            you(),
            &put_onto_attached(
                &onto_battlefield(this_card_in_graveyard()),
                &Filter::All(&[
                    creature(),
                    Filter::SharesCreatureTypeWithObjects(&Objects::TriggeredOn),
                ]),
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REINS: &str = Card::ReinsOfTheVinesteed;
    const BEARS: &str = Prop::GreenCreature;
    const CHANGELING: &str = Card::MothdustChangeling;
    const WOLF: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Reins of the Vinesteed returns itself to another player's creature of a shared type",
    )
    .interaction(&[CHANGELING, Card::Terror])
    .battlefield(
        P0,
        &[
            BEARS,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .battlefield(P1, &[CHANGELING, WOLF])
    .hand(P0, &[REINS, Card::Terror])
    .actions(&[
        ME.casts(REINS),
        ME.targets(BEARS),
        Resolve,
        ME.pt(BEARS, 4, 4),
        ME.casts(Card::Terror),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        ME.yes(),
        ME.has(Zone::Graveyard, BEARS, 1),
        ME.controls(REINS, 1),
        THEM.pt(CHANGELING, 3, 3),
        THEM.pt(WOLF, 3, 3),
    ])];
}
