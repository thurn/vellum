// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin, Imperious Bloodlord {2}{B}
//! Legendary Planeswalker — Sorin, loyalty 4
//!
//! +1: Target creature you control gains deathtouch and lifelink until end of turn. If it's a
//! Vampire, put a +1/+1 counter on it.
//! +1: You may sacrifice a Vampire. When you do, Sorin deals 3 damage to any target and you gain 3
//! life.
//! −3: You may put a Vampire creature card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SorinImperiousBloodlord
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                    )],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Is(
                        Objects::Target(SpecIx::new(0)),
                        Filter::Subtype(Subtype::Vampire),
                    ),
                    &add_counters(target(), CounterKind::PlusOne, 1),
                ),
            ])),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Vampire), 1),
            ),
            reflexive(Condition::Did, 3),
        ])),
        Ability::activated(Cost::loyalty(-3)).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Vampire),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                gain_life(you(), 3),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
