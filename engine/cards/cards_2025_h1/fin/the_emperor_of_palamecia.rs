// Generated from the card store by `just card header`: notes go below the end marker.
//! The Emperor of Palamecia {U}{R}
//! Legendary Creature — Human Noble Wizard, 2/2
//!
//! {T}: Add {U} or {R}. Spend this mana only to cast a noncreature spell.
//! Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1
//! counter on The Emperor of Palamecia. Then if it has three or more +1/+1 counters on it,
//! transform it.
//!
//! The Lord Master of Hell
//! Legendary Creature — Demon Noble Wizard, 3/3
//!
//! Starfall — Whenever The Lord Master of Hell attacks, it deals X damage to each opponent, where X
//! is the number of noncreature, nonland cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_ONLY: ManaRestriction = ManaRestriction {
    cast: Filter::Not(&Filter::Types(Types::CREATURE)),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

const FOUR_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

const BLUE_OR_RED: ManaSet = ManaSet {
    colors: 1 << ManaColor::Blue.index() | 1 << ManaColor::Red.index(),
    amount: 1,
};

const THREE_COUNTERS: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::PlusOne),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = card_with_shape(
    Card::TheEmperorOfPalamecia,
    PrintedShape::TheEmperorOfPalamecia,
    &[
        Printed::TheEmperorOfPalamecia.abilities(&[
            Ability::tap_for_mana(BLUE_OR_RED).spent_only(&NONCREATURE_ONLY),
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .only_if(&FOUR_MANA)
                .effect(&sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    if_then(THREE_COUNTERS, &transform(this())),
                ])),
        ]),
        Printed::TheLordMasterOfHell
            .abilities(&[whenever_attacks(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::All(&[noncreature(), nonland()]),
                )),
            })])
            .flavor_words(&[FlavorWord::new(0, "Starfall")]),
    ],
);
