// Generated from the card store by `just card header`: notes go below the end marker.
//! Huatli, Warrior Poet {3}{R}{W}
//! Legendary Planeswalker — Huatli, loyalty 3
//!
//! +2: You gain life equal to the greatest power among creatures you control.
//! 0: Create a 3/3 green Dinosaur creature token with trample.
//! −X: Huatli deals X damage divided as you choose among any number of target creatures. Creatures
//! dealt damage this way can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Huatli, Warrior Poet
static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::HuatliWarriorPoet
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
        Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &DINOSAUR, 1)),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                deal_x_divided(),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(Objects::Those),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card()
    .creating(&[&DINOSAUR]);
