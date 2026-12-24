// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamewake Phoenix {1}{R}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying, haste
//! This creature attacks each combat if able.
//! Ferocious — At the beginning of combat on your turn, if you control a creature with power 4 or
//! greater, you may pay {R}. If you do, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEROCIOUS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::FlamewakePhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .in_graveyard()
            .only_if(&FEROCIOUS)
            .effect(&sequence(&[
                may_pay(you(), mana("{R}")),
                if_then(if_you_do(), &return_to_battlefield(this())),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Ferocious")])
    .card();
