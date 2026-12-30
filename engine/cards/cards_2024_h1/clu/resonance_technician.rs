// Generated from the card store by `just card header`: notes go below the end marker.
//! Resonance Technician {3}{U/R}{U/R}
//! Creature — Weird Detective, 4/4
//!
//! Flying
//! When this creature enters, you may discard a card. If you do, investigate twice.
//! {T}, Tap X untapped artifacts you control: Copy target instant or sorcery spell you control with
//! mana value X. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static INVESTIGATE_TWICE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 2,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::ResonanceTechnician
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &Effect::Keyword(&INVESTIGATE_TWICE)),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::tap_x(Filter::Types(Types::ARTIFACT)),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::Whose(&Players::You),
                mana_value_is_x(),
            ]),
        ))
        .effect(&copy_spell(target())),
    ])
    .card()
    .creating(&[&CLUE]);
