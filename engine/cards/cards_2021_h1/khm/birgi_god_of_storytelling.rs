// Generated from the card store by `just card header`: notes go below the end marker.
//! Birgi, God of Storytelling {2}{R}
//! Legendary Creature — God, 3/3
//!
//! Whenever you cast a spell, add {R}. Until end of turn, you don't lose this mana as steps and
//! phases end.
//! Creatures you control can boast twice during each of your turns rather than once.
//!
//! Harnfel, Horn of Bounty {4}{R}
//! Legendary Artifact
//!
//! Discard a card: Exile the top two cards of your library. You may play those cards this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures you control can boast twice during each of your turns rather than once."
const BOAST_TWICE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: permanents(creature_you_control()),
        rule: PermanentRule::BoastTwice,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = card_with_shape(
    Card::BirgiGodOfStorytelling,
    PrintedShape::BirgiGodOfStorytelling,
    &[
        Printed::BirgiGodOfStorytelling.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&Effect::Mana(
                ManaGain::Kept {
                    player: Players::You,
                    color: ManaColor::Red,
                    amount: Amount::Fixed(1),
                    until: Duration::EndOfTurn,
                },
            )),
            Ability::rule_change(&BOAST_TWICE),
        ]),
        Printed::HarnfelHornOfBounty.abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::discard(Filter::Any),
        ]))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ]))]),
    ],
);
