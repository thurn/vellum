// Generated from the card store by `just card header`: notes go below the end marker.
//! Blink {2}{U}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, III — Choose target creature. Its owner shuffles it into their library, then investigates.
//! (They create a Clue token.)
//! II, IV — Create a 2/2 black Alien Angel artifact creature token with first strike, vigilance,
//! and "Whenever an opponent casts a creature spell, this token isn't a creature until end of
//! turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ALIEN_ANGEL: CardDef = Token::AlienAngelToken
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::EachOpponent, Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        this(),
        &[Modification::RemoveTypes(Types::CREATURE)],
        Duration::EndOfTurn,
    ))])
    .card();

const SHUFFLE_STEPS: &[Effect] = &[
    shuffle_into(owner_of(target()), target()),
    Effect::Keyword(&KeywordEffect::Investigate {
        player: owner_of(target()),
        count: 1,
        token: &crate::tokens::CLUE,
    }),
];

/// "Its owner shuffles it into their library, then investigates."
const SHUFFLE_AWAY: Effect = sequence(SHUFFLE_STEPS);

pub static CARD: CardDef = Printed::Blink
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::creature())
            .effect(&SHUFFLE_AWAY),
        Ability::chapter(2).effect(&create_tokens(you(), &ALIEN_ANGEL, 1)),
        Ability::chapter(3)
            .target(&TargetSpec::creature())
            .effect(&SHUFFLE_AWAY),
        Ability::chapter(4).effect(&create_tokens(you(), &ALIEN_ANGEL, 1)),
    ])
    .wordings(&[
        Wording::of(0).says_owner_shuffles(),
        Wording::of(2).says_owner_shuffles(),
    ])
    .card()
    .creating(&[&ALIEN_ANGEL, &crate::tokens::CLUE]);
