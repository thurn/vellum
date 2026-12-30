// Generated from the card store by `just card header`: notes go below the end marker.
//! Drach'Nyen {4}{B}{R}
//! Legendary Artifact — Equipment
//!
//! Echo of the First Murder — When Drach'Nyen enters, exile up to one target creature.
//! Daemon Sword — Equipped creature has menace and gets +X/+0, where X is the exiled card's power.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The exiled card's power", or their total if the ability exiled more than one.
static EXILED_POWER: Amount = Amount::Power(Objects::ExiledWithThis);

pub static CARD: CardDef = Printed::Drachnyen
    .abilities(&[
        when_enters(&exile_linked(target())).target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::MENACE),
                Modification::plus_pt_by(&EXILED_POWER, &Amount::Fixed(0)),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Echo of the First Murder"),
        FlavorWord::new(1, "Daemon Sword"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRACHNYEN: &str = Card::Drachnyen;
    const BEARS: &str = Prop::GreenCreature;
    const GIANT: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Drach'Nyen gives the equipped creature menace and the exiled card's power",
    )
    .battlefield(
        P0,
        &[
            BEARS,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .battlefield(P1, &[GIANT])
    .hand(P0, &[DRACHNYEN])
    .actions(&[
        ME.casts(DRACHNYEN),
        Resolve,
        ME.target_count(1),
        ME.targets(GIANT),
        Resolve,
        ME.activates(DRACHNYEN, 2),
        Resolve,
        ME.pt(BEARS, 4, 2),
    ])];
}
