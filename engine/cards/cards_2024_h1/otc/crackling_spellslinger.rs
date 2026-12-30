// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Spellslinger {3}{R}{R}
//! Creature — Human Wizard, 2/2
//!
//! Flash
//! When this creature enters, if you cast it, the next instant or sorcery spell you cast this turn
//! has storm. (When you cast that spell, copy it for each spell cast before it this turn. You may
//! choose new targets for the copies.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CracklingSpellslinger
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&Effect::Keyword(&KeywordEffect::NextSpell(
        NextSpellEffect::NextSpellHasStorm(
            you(),
            &RuleChange {
                players: Players::You,
                what: Governed::CastSpells(instant_or_sorcery()),
                when: When::AsUsual,
            },
        ),
    )))
    .only_if(&Condition::Cast(Objects::This))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLINGER: &str = Card::CracklingSpellslinger;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The bolt after it is copied once for the Spellslinger")
                .battlefield(P0, &[Card::Mountain; 6])
                .hand(P0, &[SLINGER, BOLT])
                .interaction(&[BOLT])
                .actions(&[
                    ME.casts(SLINGER),
                    Resolve,
                    Resolve,
                    ME.casts(BOLT),
                    ME.targets_player(THEM),
                    stack(2),
                    Resolve,
                    ME.targets_player(THEM),
                    stack(2),
                    Resolve,
                    Resolve,
                    THEM.life(14),
                ]),
        ];
}
