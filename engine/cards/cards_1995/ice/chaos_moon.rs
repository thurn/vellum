// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Moon {3}{R}
//! Enchantment
//!
//! At the beginning of each upkeep, count the number of permanents. If the number is odd, until end
//! of turn, red creatures get +1/+1 and whenever a player taps a Mountain for mana, that player
//! adds an additional {R}. If the number is even, until end of turn, red creatures get -1/-1 and if
//! a player taps a Mountain for mana, that Mountain produces colorless mana instead of any other
//! type.
// End of the generated card header.

use crate::prelude::*;

const PERMANENTS: Amount = Amount::Count(&permanents(Filter::Any));
/// The number of permanents is even: it is twice its half.
const EVEN: Condition = Condition::Compare(
    Amount::Times(
        2,
        &Amount::Half {
            of: &PERMANENTS,
            round_up: false,
        },
    ),
    Comparison::Equal,
    PERMANENTS,
);
const RED_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Colors(Colors::RED),
]));
const MOUNTAIN: Filter = Filter::Subtype(Subtype::Mountain);

static EXTRA_RED: ManaChange = ManaChange::Adds {
    tapped: Tapped::A(MOUNTAIN),
    added: Added::Of(ManaSet::one(ManaColor::Red)),
    produced: None,
};
static COLORLESS: ManaChange = ManaChange::ReplaceType {
    tapped: MOUNTAIN,
    to: ManaColor::Colorless,
};

const ODD_PART: Effect = sequence(&[
    modify(
        RED_CREATURES,
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ),
    change_mana(&EXTRA_RED, Duration::EndOfTurn),
]);
const EVEN_PART: Effect = sequence(&[
    modify(
        RED_CREATURES,
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ),
    change_mana(&COLORLESS, Duration::EndOfTurn),
]);

pub static CARD: CardDef =
    Printed::ChaosMoon
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .effect(&if_else(Condition::Not(&EVEN), &ODD_PART, &EVEN_PART)),
        ])
        .card();
