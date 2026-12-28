// Generated from the card store by `just card header`: notes go below the end marker.
//! Stilt-Man, Towering Terror {2}{R}
//! Legendary Creature — Human Rogue Villain, 4/2
//!
//! Reach
//! Whenever one or more Villains you control deal combat damage to a player, gain control of target
//! noncreature, nonland permanent that player controls until the end of your next turn. It gains
//! "This permanent can't be sacrificed" until the end of your next turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static UNSACRIFICEABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeSacrificed(Objects::This),
    when: When::Never,
};

pub static CARD: CardDef = Printed::StiltManToweringTerror
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        Filter::All(&[
            Filter::Subtype(Subtype::Villain),
            Filter::Whose(&Players::You),
        ]),
        Players::EachPlayer,
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Whose(&Players::ThatPlayer),
        ]),
    ))
    .effect(&sequence(&[
        modify(
            target(),
            &[Modification::Control],
            Duration::EndOfYourNextTurn,
        ),
        modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfYourNextTurn,
        ),
    ]))])
    .grants(&[Ability::rule_change(&UNSACRIFICEABLE)])
    .card();
