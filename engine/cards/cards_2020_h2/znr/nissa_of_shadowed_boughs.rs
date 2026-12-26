// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa of Shadowed Boughs {2}{B}{G}
//! Legendary Planeswalker — Nissa, loyalty 4
//!
//! Landfall — Whenever a land you control enters, put a loyalty counter on Nissa.
//! +1: Untap target land you control. You may have it become a 3/3 Elemental creature with haste
//! and menace until end of turn. It's still a land.
//! −5: You may put a creature card with mana value less than or equal to the number of lands you
//! control onto the battlefield from your hand or graveyard with two +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LAND: Filter = Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);
const LANDFALL: Trigger = Trigger::of(TriggerEvent::Enters, vellum_card::Subject::A(YOUR_LAND));
const CREATURE_WITHIN_LIMIT: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Count(&permanents(YOUR_LAND))),
    ),
]);

pub static CARD: CardDef = Printed::NissaOfShadowedBoughs
    .abilities(&[
        Ability::triggered(&LANDFALL)
            .landfall()
            .effect(&add_counters(this(), CounterKind::Loyalty, 1)),
        Ability::loyalty(1)
            .target(&TargetSpec::one(TargetKind::Permanent, YOUR_LAND))
            .effect(&sequence(&[
                Effect::Untap(target()),
                may(
                    you(),
                    &sequence(&[
                        modify(
                            target(),
                            &[
                                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                                Modification::AddKeywords(Keywords::HASTE),
                                Modification::AddKeywords(Keywords::MENACE),
                                Modification::AddTypes(Types::CREATURE),
                                Modification::AddSubtype(Subtype::Elemental),
                            ],
                            Duration::EndOfTurn,
                        ),
                        modify(
                            target(),
                            &[Modification::AddTypes(Types::LAND)],
                            Duration::EndOfTurn,
                        ),
                    ]),
                ),
            ])),
        Ability::loyalty(-5).effect(&sequence(&[
            may_choose_hidden(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &Players::You, CREATURE_WITHIN_LIMIT),
                    &cards_in(Zone::Graveyard, &Players::You, CREATURE_WITHIN_LIMIT),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
                ..onto_battlefield_under(those(), you())
            }),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
