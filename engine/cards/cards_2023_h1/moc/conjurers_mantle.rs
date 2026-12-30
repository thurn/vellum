// Generated from the card store by `just card header`: notes go below the end marker.
//! Conjurer's Mantle {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has vigilance.
//! Whenever equipped creature attacks, look at the top six cards of your library. You may reveal a
//! card that shares a creature type with that creature from among them and put it into your hand.
//! Put the rest on the bottom of your library in a random order.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ConjurersMantle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo)).effect(
            &dig(
                you(),
                6,
                Taken::Choose(&may_reveal_into_hand(Filter::SharesCreatureTypeWithObjects(
                    &Objects::TriggeredOn,
                ))),
                LibraryOrder::Random,
            ),
        ),
        Ability::equip(mana("{1}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MANTLE: &str = Card::ConjurersMantle;
    const ELF: &str = Card::Wellwisher;
    const KIN: &str = Card::ElvishMystic;
    const NATURALIZE: &str = Card::Naturalize;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the attacker keeps its creature types after the Equipment leaves")
            .interaction(&[NATURALIZE, ELF, KIN])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[MANTLE, ELF, Card::Plains])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[NATURALIZE])
            .library(P0, &[KIN, Card::Island, Card::Island])
            .actions(&[
                ME.activates(MANTLE, 2),
                ME.passes(),
                THEM.passes(),
                ME.pt(ELF, 2, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(ELF),
                ME.passes(),
                THEM.casts(NATURALIZE),
                ME.passes(),
                ME.has(Zone::Graveyard, MANTLE, 1),
                ME.passes(),
                ME.yes(),
                ME.has(Zone::Hand, KIN, 1),
            ]),
        Scenario::new("an attacker that dies first is compared as it last existed")
            .interaction(&[BOLT, ELF, KIN])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[MANTLE, ELF, Card::Plains])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .library(P0, &[KIN, Card::Island, Card::Island])
            .actions(&[
                ME.activates(MANTLE, 2),
                ME.passes(),
                THEM.passes(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(ELF),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets(ELF),
                ME.passes(),
                ME.has(Zone::Graveyard, ELF, 1),
                ME.yes(),
                ME.has(Zone::Hand, KIN, 1),
            ]),
    ];
}
