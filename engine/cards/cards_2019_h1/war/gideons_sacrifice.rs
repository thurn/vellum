// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Sacrifice {W}
//! Instant
//!
//! Choose a creature or planeswalker you control. All damage that would be dealt this turn to you
//! and permanents you control is dealt to the chosen permanent instead (if it's still on the
//! battlefield).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static TO_YOU_AND_YOURS: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Both(Players::You, permanents(yours()))),
    combat: None,
};

pub static CARD: CardDef = Printed::GideonsSacrifice
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose(
            you(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                yours(),
            ])),
            Prompt::new(Purpose::Choose).most(1),
        ),
        Effect::ReplaceDamage {
            matching: &TO_YOU_AND_YOURS,
            rewrite: Rewrite::DealtTo(those()),
            duration: Duration::EndOfTurn,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SACRIFICE: &str = Card::GideonsSacrifice;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Gideon's Sacrifice deals damage to you and your creatures to the chosen one",
    )
    .interaction(&[Card::Shock, Card::SerraAngel])
    .hand(P0, &[SACRIFICE])
    .hand(P1, &[Card::Shock, Card::Shock])
    .battlefield(P0, &[Card::SerraAngel, Card::GrizzlyBears, Card::Plains])
    .battlefield(P1, &[Card::Mountain, Card::Mountain])
    .actions(&[
        ME.casts(SACRIFICE),
        Resolve,
        ME.picks(Card::SerraAngel),
        THEM.casts(Card::Shock),
        THEM.targets(Card::GrizzlyBears),
        Resolve,
        ME.has(Zone::Battlefield, Card::GrizzlyBears, 1),
        ME.passes(),
        THEM.casts(Card::Shock),
        THEM.targets_player(ME),
        ME.life(20),
        ME.has(Zone::Graveyard, Card::SerraAngel, 1),
    ])];
}
