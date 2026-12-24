// Generated from the card store by `just card header`: notes go below the end marker.
//! Lasyd Prowler {2}{G}{G}
//! Creature — Snake Ranger, 5/5
//!
//! When this creature enters, you may mill cards equal to the number of lands you control.
//! Renew — {1}{G}, Exile this card from your graveyard: Put X +1/+1 counters on target creature,
//! where X is the number of land cards in your graveyard. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LasydProwler
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::Mill {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            },
        )),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::LAND),
            )),
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Renew")])
    .card();
