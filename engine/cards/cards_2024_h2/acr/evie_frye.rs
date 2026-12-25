// Generated from the card store by `just card header`: notes go below the end marker.
//! Evie Frye {1}{U}
//! Legendary Creature — Human Assassin, 2/1
//!
//! Partner with Jacob Frye (When this creature enters, target player may put Jacob into their hand
//! from their library, then shuffle.)
//! {1}, {T}: Draw a card, then discard a card. When you discard a creature card this way, target
//! creature you control can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_DISCARDED: Objects =
    Objects::Matching(&Objects::Those, Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::EvieFrye
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Jacob Frye")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Jacob Frye"))),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            reflexive(
                Condition::Compare(
                    Amount::Count(&CREATURE_DISCARDED),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                3,
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
