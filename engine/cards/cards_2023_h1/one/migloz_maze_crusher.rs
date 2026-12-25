// Generated from the card store by `just card header`: notes go below the end marker.
//! Migloz, Maze Crusher {1}{R}{G}
//! Legendary Creature — Phyrexian Beast, 4/4
//!
//! Migloz enters with five oil counters on it.
//! {1}, Remove an oil counter from Migloz: It gains vigilance and menace until end of turn.
//! {2}, Remove two oil counters from Migloz: It gets +2/+2 until end of turn.
//! {3}, Remove three oil counters from Migloz: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiglozMazeCrusher
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(5),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::remove(CounterKind::Oil)])).effect(
            &modify(
                this(),
                &[
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            ),
        ),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove_n(CounterKind::Oil, 2)],
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::remove_n(CounterKind::Oil, 3)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
