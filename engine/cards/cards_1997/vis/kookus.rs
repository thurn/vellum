// Generated from the card store by `just card header`: notes go below the end marker.
//! Kookus {3}{R}{R}
//! Creature — Djinn, 3/5
//!
//! Trample
//! At the beginning of your upkeep, if you don't control a creature named Keeper of Kookus, this
//! creature deals 3 damage to you and attacks this turn if able.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_KEEPER: Condition = Condition::Not(&Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Named("Keeper of Kookus"),
        Filter::Types(Types::CREATURE),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
));
static MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(Objects::This),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Kookus
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&NO_KEEPER)
            .effect(&sequence(&[
                deal_damage_to(you(), 3),
                change_rule(&MUST_ATTACK, Duration::EndOfTurn),
            ])),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
