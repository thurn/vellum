// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoner's Sending {1}{W}
//! Enchantment
//!
//! At the beginning of your end step, you may exile target creature card from a graveyard. If you
//! do, create a 1/1 white Spirit creature token with flying. Put a +1/+1 counter on it if the
//! exiled card's mana value is 4 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SummonersSending
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, creature()))
            .effect(&sequence(&[
                may(you(), &exile(target())),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        create_tokens(you(), &SPIRIT, 1),
                        if_then(
                            Condition::Compare(
                                Amount::ManaValue(target()),
                                Comparison::AtLeast,
                                Amount::Fixed(4),
                            ),
                            &add_counters(those(), CounterKind::PlusOne, 1),
                        ),
                    ]),
                ),
            ])),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
