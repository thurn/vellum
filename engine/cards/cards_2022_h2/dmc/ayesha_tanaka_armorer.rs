// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayesha Tanaka, Armorer {3}{W}{U}
//! Legendary Creature — Human Artificer, 2/4
//!
//! Whenever Ayesha Tanaka attacks, look at the top four cards of your library. You may put any
//! number of artifact cards with mana value less than or equal to Ayesha Tanaka's power from among
//! them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.
//! Ayesha Tanaka can't be blocked as long as defending player controls three or more artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AyeshaTanakaArmorer
    .abilities(&[
        whenever_attacks(&dig_choose(
            you(),
            4,
            &Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::Power(Objects::This)),
                    ),
                ]),
                to: PutTo::Battlefield { tapped: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::DefendingPlayer),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
