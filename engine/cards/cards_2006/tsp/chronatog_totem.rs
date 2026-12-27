// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronatog Totem {3}
//! Artifact
//!
//! {T}: Add {U}.
//! {1}{U}: This artifact becomes a 1/2 blue Atog artifact creature until end of turn.
//! {0}: This creature gets +3/+3 until end of turn. You skip your next turn. Activate only once
//! each turn and only if this permanent is a creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::ChronatogTotem
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(2)),
                Modification::SetColors(Colors::BLUE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Atog),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{0}")))
            .effect(&sequence(&[
                modify(this(), &[Modification::ModifyPt(3, 3)], Duration::EndOfTurn),
                Effect::Keyword(&SKIP_TURN),
            ]))
            .once_each_turn()
            .only_if(&Condition::Is(this(), Filter::Types(Types::CREATURE))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
