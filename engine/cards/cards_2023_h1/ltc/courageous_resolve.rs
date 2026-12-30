// Generated from the card store by `just card header`: notes go below the end marker.
//! Courageous Resolve {2}{W}
//! Instant
//!
//! Up to one target creature you control gains protection from each of your opponents until end of
//! turn. Draw a card. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by
//! anything controlled by those players.)
//! Fateful hour — If you have 5 or less life, you can't lose life this turn, you can't lose the
//! game this turn, and your opponents can't win the game this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_LOSE_LIFE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::CANT_LOSE_LIFE),
    when: When::AsUsual,
};

static CANT_LOSE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
    when: When::AsUsual,
};

static CANT_WIN: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::Player(PlayerRules::CANT_WIN_GAME),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CourageousResolve
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddProtection(Protection::YOUR_OPPONENTS)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtMost,
                    Amount::Fixed(5),
                ),
                &sequence(&[
                    change_rule(&CANT_LOSE_LIFE, Duration::EndOfTurn),
                    change_rule(&CANT_LOSE, Duration::EndOfTurn),
                    change_rule(&CANT_WIN, Duration::EndOfTurn),
                ]),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop, Join::And, Join::And])])
    .flavor_words(&[FlavorWord::last(0, "Fateful hour")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
