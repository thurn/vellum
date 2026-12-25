// Generated from the card store by `just card header`: notes go below the end marker.
//! Dredging Claw {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has menace. (It can't be blocked except by two or more
//! creatures.)
//! Whenever a creature enters from your graveyard, you may attach this Equipment to it.
//! Equip {1}{B} ({1}{B}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_FROM_YOUR_GRAVEYARD: Trigger = Trigger::of(
    vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard),
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::DredgingClaw
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&ENTERS_FROM_YOUR_GRAVEYARD)
            .effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{1}{B}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dredging Claw attaches to a creature entering from your graveyard")
            .interaction(&[Card::Reanimate])
            .battlefield(P0, &[Card::DredgingClaw, Card::Swamp])
            .hand(P0, &[Card::Reanimate])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::Reanimate),
                Resolve,
                Resolve,
                ME.yes(),
                ME.pt(Prop::Vanilla, 3, 1),
            ]),
        Scenario::new(
            "Dredging Claw does not trigger when a creature enters from an opponent's graveyard",
        )
        .interaction(&[Card::Reanimate])
        .battlefield(P0, &[Card::DredgingClaw, Card::Swamp])
        .hand(P0, &[Card::Reanimate])
        .graveyard(P1, &[Prop::Vanilla])
        .actions(&[
            ME.casts(Card::Reanimate),
            Resolve,
            ME.pt(Prop::Vanilla, 2, 1),
        ]),
    ];
}
