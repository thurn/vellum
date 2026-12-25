// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballad of the Black Flag {1}{U}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Mill three cards. You may put a historic card from among them into your hand.
//! (Artifacts, legendaries, and Sagas are historic.)
//! IV — Historic spells you cast this turn cost {2} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MILL_THEN_TAKE: Effect = sequence(&[
    mill(you(), 3),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::Historic),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
]);

pub static CARD: CardDef = Printed::BalladOfTheBlackFlag
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&MILL_THEN_TAKE),
        Ability::chapter(4).effect(&change_rule(
            &RuleChange::spell_costs(Players::You, Filter::Historic, SpellCost::Less(2)),
            Duration::EndOfTurn,
        )),
    ])
    .card();
