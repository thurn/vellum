// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Eggwatcher {2}{G}
//! Creature — Snake Shaman, 1/1
//!
//! {2}{G}, {T}: Create a 1/1 green Snake creature token. If you control ten or more creatures, flip
//! this creature.
//!
//! Shidako, Broodmistress
//! Legendary Creature — Snake Shaman, 3/3
//!
//! {G}, Sacrifice a creature: Target creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SNAKE: CardDef = Token::SnakeToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::OrochiEggwatcher,
    PrintedShape::OrochiEggwatcher,
    &[
        Printed::OrochiEggwatcher.abilities(&[Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            create_tokens(you(), &SNAKE, 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(creature_you_control())),
                    Comparison::AtLeast,
                    Amount::Fixed(10),
                ),
                &flip(this()),
            ),
        ]))]),
        Printed::ShidakoBroodmistress.abilities(&[Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))]),
    ],
)
.creating(&[&SNAKE]);
