// Generated from the card store by `just card header`: notes go below the end marker.
//! Hofri Ghostforge {3}{R}{W}
//! Legendary Creature — Dwarf Cleric, 4/5
//!
//! Spirits you control get +1/+1 and have trample and haste.
//! Whenever another nontoken creature you control dies, exile it. If you do, create a token that's
//! a copy of that creature, except it's a Spirit in addition to its other types and it has "When
//! this token leaves the battlefield, return the exiled card to its owner's graveyard."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::HofriGhostforge
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[yours(), Filter::Subtype(Subtype::Spirit)])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
            ],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::Another(Filter::All(&[creature(), yours(), nontoken()])),
        ))
        .effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_copy_except(you(), Objects::TriggeredOn, ExceptIx::new(0)),
                    Effect::Keyword(&KeywordEffect::LinkExiled {
                        cards: Objects::ExiledThisWay,
                        to: those(),
                    }),
                ]),
            ),
        ])),
    ])
    .grants(&[Ability::triggered(&Trigger::LEAVES).effect(&put_into_graveyard(exiled_with_this()))])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Spirit),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();
