// Generated from the card store by `just card header`: notes go below the end marker.
//! G'raha Tia, Scion Reborn {W}{U}{B}
//! Legendary Creature — Cat Wizard, 2/3
//!
//! Lifelink
//! Throw Wide the Gates — Whenever you cast a noncreature spell, you may pay X life, where X is
//! that spell's mana value. If you do, create a 1/1 colorless Hero creature token and put X +1/+1
//! counters on it. Do this only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HERO: CardDef = Token::HeroToken.card();
const X: Amount = Amount::ManaValue(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::GrahaTiaScionReborn
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of_parts(&[CostPart::LifeFor(&X)])),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        create_tokens(you(), &HERO, 1),
                        Effect::AddCounters {
                            objects: those(),
                            kind: CounterKind::PlusOne,
                            count: X,
                        },
                    ]),
                ),
            ]))
            .where_x()
            .do_only_once_each_turn(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Throw Wide the Gates")])
    .card()
    .creating(&[&HERO]);
