// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of Captain America {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Put a +1/+1 counter on target creature you control. It gains first strike and vigilance
//! until end of turn.
//! II — Create a colorless Equipment artifact token named Sturdy Shield with "Equipped creature
//! gets +1/+2" and equip {2}.
//! III — Tap up to one target creature and put a stun counter on it.
// End of the generated card header.
// Provisional (unread b99cd2f13336, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Origin of Captain America
static STURDY_SHIELD: CardDef = Token::SturdyShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::equip(ManaCost::generic(2)),
    ])
    .card();

pub static CARD: CardDef = Printed::OriginOfCaptainAmerica
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::chapter(2).effect(&create_tokens(you(), &STURDY_SHIELD, 1)),
        Ability::chapter(3)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card()
    .creating(&[&STURDY_SHIELD]);
