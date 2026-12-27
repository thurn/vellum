// Generated from the card store by `just card header`: notes go below the end marker.
//! Alluring Siren {1}{U}
//! Creature — Siren, 1/1
//!
//! {T}: Target creature an opponent controls attacks you this turn if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlluringSiren
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::AttacksPlayerIfAble(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIREN: &str = Card::AlluringSiren;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "If the targeted creature would be able to attack either you or a planeswalker
        // you control, it must attack you". With two players to attack, it is the one who controls
        // the ability, and not every opponent of the creature's owner.
        Scenario::new("the creature attacks the player who activated the ability, not another")
            .seats(3)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[BEARS])
            .battlefield(P2, &[SIREN])
            .actions(&[
                Player(P2).activates(SIREN, 0),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P0).tapped(BEARS, 1),
                Player(P1).life(20),
                Player(P2).life(18),
            ]),
    ];
}
