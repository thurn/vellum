// Generated from the card store by `just card header`: notes go below the end marker.
//! Goro-Goro, Disciple of Ryusei {1}{R}
//! Legendary Creature — Goblin Samurai, 2/2
//!
//! {R}: Creatures you control gain haste until end of turn.
//! {3}{R}{R}: Create a 5/5 red Dragon Spirit creature token with flying. Activate only if you
//! control an attacking modified creature. (Equipment, Auras you control, and counters are
//! modifications.)
// End of the generated card header.
// Provisional (unread 8f3fdb55ea21, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goro-Goro, Disciple of Ryusei
static DRAGON_SPIRIT: CardDef = Token::DragonSpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GoroGoroDiscipleOfRyusei
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{3}{R}{R}")))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Attacking,
                    Filter::Modified,
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &DRAGON_SPIRIT, 1)),
    ])
    .card()
    .creating(&[&DRAGON_SPIRIT]);
