// Generated from the card store by `just card header`: notes go below the end marker.
//! Truth or Consequences {2}{U}{R}
//! Sorcery
//!
//! Secret council — Each player secretly votes for truth or consequences, then those votes are
//! revealed. You draw cards equal to the number of truth votes. Then choose an opponent at random.
//! Truth or Consequences deals 3 damage to that player for each consequences vote.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRUTH: Amount = Amount::Votes(0);
const CONSEQUENCES: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::TruthOrConsequences
    .abilities(&[Ability::spell().effect(&Effect::secret_vote(
        &["truth", "consequences"],
        &sequence(&[
            Effect::Draw {
                player: you(),
                count: TRUTH,
            },
            Effect::Choice(ChoiceEffect::OpponentAtRandom {
                not_attacked_last_combat: false,
            }),
            Effect::DealDamage {
                to: Recipients::Players(Players::Chosen),
                amount: Amount::Times(3, &CONSEQUENCES),
            },
        ]),
    ))])
    .card();
