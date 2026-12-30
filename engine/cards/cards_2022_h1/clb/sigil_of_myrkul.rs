// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil of Myrkul {2}{B}
//! Enchantment
//!
//! At the beginning of combat on your turn, mill a card. When you do, if there are four or more
//! creature cards in your graveyard, put a +1/+1 counter on target creature you control and it
//! gains deathtouch until end of turn. (To mill a card, put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_CREATURE_CARDS: Condition = Condition::Compare(
    Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature())),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::SigilOfMyrkul
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&sequence(&[mill(you(), 1), reflexive(Condition::Did, 1)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .only_if(&FOUR_CREATURE_CARDS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
