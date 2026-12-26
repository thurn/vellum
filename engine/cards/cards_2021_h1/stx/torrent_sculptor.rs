// Generated from the card store by `just card header`: notes go below the end marker.
//! Torrent Sculptor {2}{U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! When this creature enters, exile an instant or sorcery card from your graveyard. Put a number of
//! +1/+1 counters on this creature equal to half that card's mana value, rounded up.
//!
//! Flamethrower Sonata {1}{R}
//! Sorcery
//!
//! Discard a card, then draw a card. When you discard an instant or sorcery card this way,
//! Flamethrower Sonata deals damage equal to that card's mana value to target creature or
//! planeswalker you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TorrentSculptor,
    PrintedShape::TorrentSculptor,
    &[
        Printed::TorrentSculptor
            .abilities(&[
                Ability::ward(Cost::mana(mana("{2}"))),
                when_enters(&sequence(&[
                    choose(
                        you(),
                        cards_in(Zone::Graveyard, &you(), instant_or_sorcery()),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Exile, Place::None),
                    ),
                    exile(those()),
                    Effect::AddCounters {
                        objects: this(),
                        kind: CounterKind::PlusOne,
                        count: Amount::Half {
                            of: &Amount::ManaValue(Objects::Those),
                            round_up: true,
                        },
                    },
                ])),
            ]),
        Printed::FlamethrowerSonata
            .abilities(&[
                Ability::spell().effect(&sequence(&[
                    discard(you(), 1),
                    draw(you(), 1),
                    reflexive_carrying(
                        Condition::Is(Objects::Discarded, instant_or_sorcery()),
                        1,
                        &Amount::ManaValue(Objects::Discarded),
                    ),
                ])),
                Ability::triggered(&Trigger::REFLEXIVE)
                    .target(&TargetSpec::permanent(Filter::All(&[
                        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                        Filter::Not(&yours()),
                    ])))
                    .effect(&Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Carried,
                    }),
            ]),
    ],
);
