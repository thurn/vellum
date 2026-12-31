// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of the Ages {6}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}, Sacrifice this artifact and any number of creatures you control: This artifact deals X
//! damage to any target, where X is the total power of the creatures sacrificed this way, then
//! exile this artifact and those creature cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SwordOfTheAges
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::SACRIFICE,
            CostPart::sacrifice_any_number_of_others(creature()),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Paid(PaidAmount::TotalPowerPaid),
            },
            exile(Objects::Paid(CostAction::Sacrifice)),
        ]))
        .where_x(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWORD: &str = Card::SwordOfTheAges;
    const BEARS: &str = Prop::GreenCreature;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the creatures' total power is dealt and their cards are exiled")
            .battlefield(P0, &[SWORD, BEARS, ELK, Prop::Flier])
            .actions(&[
                ME.activates(SWORD, 1),
                ME.targets_player(THEM),
                ME.picks_up_to(BEARS),
                ME.picks_up_to(ELK),
                ME.done_picking(),
                ME.has(Zone::Graveyard, SWORD, 1),
                Resolve,
                THEM.life(16),
                ME.has(Zone::Exile, SWORD, 1),
                ME.has(Zone::Exile, BEARS, 1),
                ME.has(Zone::Exile, ELK, 1),
                ME.controls(Prop::Flier, 1),
            ]),
        Scenario::new("with no creature sacrificed it deals no damage and is exiled")
            .battlefield(P0, &[SWORD, BEARS])
            .actions(&[
                ME.activates(SWORD, 1),
                ME.targets_player(THEM),
                ME.done_picking(),
                Resolve,
                THEM.life(20),
                ME.has(Zone::Exile, SWORD, 1),
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("power counts as it last was on the battlefield")
            .interaction(&[Card::GloriousAnthem])
            .battlefield(P0, &[SWORD, BEARS, Card::GloriousAnthem])
            .actions(&[
                ME.activates(SWORD, 1),
                ME.targets_player(THEM),
                ME.picks_up_to(BEARS),
                Resolve,
                THEM.life(17),
                ME.has(Zone::Exile, BEARS, 1),
            ]),
    ];
}
