// Generated from the card store by `just card header`: notes go below the end marker.
//! Elusive Tormentor {2}{B}{B}
//! Creature — Vampire Wizard, 4/4
//!
//! {1}, Discard a card: Transform this creature.
//!
//! Insidious Mist
//! Creature — Elemental, 0/1
//!
//! Hexproof, indestructible
//! This creature can't block and can't be blocked.
//! Whenever this creature attacks and isn't blocked, you may pay {2}{B}. If you do, transform it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ElusiveTormentor,
    PrintedShape::ElusiveTormentor,
    &[
        Printed::ElusiveTormentor.abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::discard(Filter::Any)],
        ))
        .effect(&transform(this()))]),
        Printed::InsidiousMist
            .keywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::Block(Objects::This),
                    when: When::Never,
                }),
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(Objects::This),
                    when: When::AsUsual,
                })
                .in_paragraph_before(),
                Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
                    may_pay(you(), mana("{2}{B}")),
                    if_then(if_you_do(), &transform(this())),
                ])),
            ]),
    ],
);
