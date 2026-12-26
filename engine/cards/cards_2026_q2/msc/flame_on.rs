// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame On! {4}{R}
//! Sorcery
//!
//! Put X +1/+1 counters on target creature, where X is the number of noncreature, nonland cards in
//! your graveyard. It gains flying until end of turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 9c2260fa3c72, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameOn
    .abilities(&[
        Ability::spell()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::All(&[
                            Filter::Not(&Filter::Types(Types::CREATURE)),
                            Filter::Not(&Filter::Types(Types::LAND)),
                        ]),
                    )),
                },
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::rebound(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
