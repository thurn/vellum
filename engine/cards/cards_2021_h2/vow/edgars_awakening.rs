// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar's Awakening {3}{B}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield.
//! When you discard this card, you may pay {B}. When you do, return target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_CARD: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::EdgarsAwakening
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                YOUR_CREATURE_CARD,
            ))
            .effect(&return_to_battlefield(target())),
        Ability::triggered(&Trigger::DISCARDED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&sequence(&[
                may_pay(you(), mana("{B}")),
                reflexive(Condition::Did, 2),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                YOUR_CREATURE_CARD,
            ))
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AWAKENING: &str = Card::EdgarsAwakening;

    const LOOTING: Scenario = Scenario::setup()
        .interaction(&[Card::MerfolkLooter])
        .hand(P0, &[AWAKENING])
        .battlefield(P0, &[Card::MerfolkLooter, Card::Swamp])
        .graveyard(P0, &[Prop::GreenCreature]);

    pub const SCENARIOS: &[Scenario] = &[
        LOOTING
            .titled("Discarding Edgar's Awakening and paying returns a creature card to hand")
            .actions(&[
                ME.activates(Card::MerfolkLooter, 0),
                Resolve,
                ME.picks(AWAKENING),
                stack(1),
                Resolve,
                ME.yes(),
                Resolve,
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
                ME.has(Zone::Graveyard, AWAKENING, 1),
            ]),
        LOOTING
            .titled("Discarding another card doesn't trigger Edgar's Awakening")
            .actions(&[
                ME.activates(Card::MerfolkLooter, 0),
                Resolve,
                ME.picks(Card::Island),
                stack(0),
                ME.has(Zone::Hand, AWAKENING, 1),
            ]),
    ];
}
