// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ur-Dragon {4}{W}{U}{B}{R}{G}
//! Legendary Creature — Dragon Avatar, 10/10
//!
//! Eminence — As long as The Ur-Dragon is in the command zone or on the battlefield, other Dragon
//! spells you cast cost {1} less to cast.
//! Flying
//! Whenever one or more Dragons you control attack, draw that many cards, then you may put a
//! permanent card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheUrDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Dragon),
            SpellCost::Less(1),
        ))
        .eminence(),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Dragon),
            Declared::ANY,
        ))
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: carried(),
            },
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();
