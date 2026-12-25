// Generated from the card store by `just card header`: notes go below the end marker.
//! The Destined Black Mage {2}{B}
//! Legendary Creature — Human Wizard, 3/2
//!
//! Deathtouch
//! {B}, {T}: Another target creature you control gains deathtouch until end of turn.
//! Whenever you cast a noncreature spell, The Destined Black Mage deals 1 damage to each opponent.
//! If you have a full party, it deals 3 damage to each opponent instead.
// End of the generated card header.
// Provisional (unread 0175babf060b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDestinedBlackMage
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&if_else(
            Condition::Compare(
                Amount::Party(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(3),
            },
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        )),
    ])
    .card();
