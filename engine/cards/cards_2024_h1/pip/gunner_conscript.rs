// Generated from the card store by `just card header`: notes go below the end marker.
//! Gunner Conscript {1}{G}
//! Creature — Human Mercenary, 2/2
//!
//! Trample
//! This creature gets +1/+1 for each Aura and Equipment attached to it.
//! When this creature dies, if it was enchanted, create a Junk token.
//! When this creature dies, if it was equipped, create a Junk token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

/// "Each Aura and Equipment attached to it."
const ATTACHED: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::AttachedTo(&Objects::This),
])));

pub static CARD: CardDef = Printed::GunnerConscript
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(&ATTACHED, &ATTACHED, PtSigns::Plus)],
        }),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                Filter::Enchanted { ours: false },
            ))
            .effect(&create_tokens(you(), &JUNK, 1)),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(Objects::TriggeredOn, Filter::Equipped))
            .effect(&create_tokens(you(), &JUNK, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::JUNK_TOKEN;

    const GUNNER: &str = Card::GunnerConscript;
    const AURA: &str = Card::HolyStrength;
    const SCIMITAR: &str = Prop::Equipment;
    const KILL: &str = Card::Murder;
    const PLAINS: &str = Card::Plains;
    const SWAMP: &str = Card::Swamp;

    /// A Gunner Conscript with an Aura (+1/+2) and an Equipment (+1/+1) at hand, and Murder.
    const fn armed(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[AURA, KILL])
            .battlefield(
                P0,
                &[GUNNER, SCIMITAR, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP],
            )
            .hand(P0, &[AURA, KILL])
    }

    pub const SCENARIOS: &[Scenario] = &[
        armed("Gunner Conscript makes two Junk tokens when it was enchanted and equipped")
            .actions(&[
                ME.casts(AURA),
                Resolve,
                ME.pt(GUNNER, 4, 5),
                ME.activates(SCIMITAR, 1),
                Resolve,
                ME.pt(GUNNER, 6, 7),
                ME.casts(KILL),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, GUNNER),
                ME.has(Zone::Graveyard, AURA, 1),
                stack(2),
                Resolve,
                ME.controls(JUNK_TOKEN, 1),
                Resolve,
                ME.controls(JUNK_TOKEN, 2),
            ]),
        armed("Gunner Conscript makes one Junk token when it was only enchanted").actions(&[
            ME.casts(AURA),
            Resolve,
            ME.casts(KILL),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(JUNK_TOKEN, 1),
        ]),
        armed("Gunner Conscript makes one Junk token when it was only equipped").actions(&[
            ME.activates(SCIMITAR, 1),
            Resolve,
            ME.pt(GUNNER, 4, 4),
            ME.casts(KILL),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(JUNK_TOKEN, 1),
        ]),
        armed("Gunner Conscript makes no Junk token when nothing was attached to it").actions(&[
            ME.casts(KILL),
            Resolve,
            ME.has(Zone::Graveyard, GUNNER, 1),
            stack(0),
            ME.controls(JUNK_TOKEN, 0),
        ]),
    ];
}
