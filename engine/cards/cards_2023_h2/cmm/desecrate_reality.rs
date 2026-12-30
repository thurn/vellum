// Generated from the card store by `just card header`: notes go below the end marker.
//! Desecrate Reality {7}
//! Instant
//!
//! For each opponent, exile up to one target permanent that player controls with an even mana
//! value. (Zero is even.)
//! Adamant — If at least three colorless mana was spent to cast this spell, return a permanent card
//! with an odd mana value from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EVEN: Filter = mana_value_even();

const ODD_PERMANENT: Filter =
    Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_odd()]);

pub static CARD: CardDef = Printed::DesecrateReality
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, EVEN).for_each_opponent())
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::SpentMana(mana("{C}{C}{C}")),
                &sequence(&[
                    choose(
                        you(),
                        cards_in(Zone::Graveyard, &Players::You, ODD_PERMANENT),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    return_to_battlefield(those()),
                ]),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
