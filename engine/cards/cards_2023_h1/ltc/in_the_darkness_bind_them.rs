// Generated from the card store by `just card header`: notes go below the end marker.
//! In the Darkness Bind Them {2}{U}{B}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Create a 3/3 black Wraith creature token with menace. The Ring tempts you.
//! IV — For each opponent, gain control of up to one target creature that player controls until end
//! of turn. Untap those creatures. They gain haste until end of turn. The Ring tempts you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: In the Darkness Bind Them
static WRAITH: CardDef = Token::WraithToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::InTheDarknessBindThem
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&sequence(&[
            create_tokens(you(), &WRAITH, 1),
            ring_tempts(you()),
        ])),
        Ability::chapter(4)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                ring_tempts(you()),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card()
    .creating(&[
        &WRAITH,
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
