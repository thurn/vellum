// Generated from the card store by `just card header`: notes go below the end marker.
//! The Master, Formed Anew {U}{B}
//! Legendary Creature — Time Lord Rogue, 0/1
//!
//! Body Thief — When you cast this spell, you may exile a creature you control and put a takeover
//! counter on it.
//! You may have The Master enter as a copy of a creature card in exile with a takeover counter on
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature card in exile with a takeover counter on it."
const TAKEN_OVER: Filter = Filter::All(&[creature(), with_counter(CounterKind::Takeover)]);

pub static CARD: CardDef = Printed::TheMasterFormedAnew
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&sequence(&[
                may_choose(
                    you(),
                    permanents(creature_you_control()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
                add_counters(those(), CounterKind::Takeover, 1),
            ])),
        Ability::replacing(&Replacement::copy_from_exile(&TAKEN_OVER)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Body Thief")])
    .card();
