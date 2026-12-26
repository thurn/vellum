// Generated from the card store by `just card header`: notes go below the end marker.
//! Mnemonic Betrayal {1}{U}{B}
//! Sorcery
//!
//! Exile all opponents' graveyards. You may cast spells from among those cards this turn, and mana
//! of any type can be spent to cast them. At the beginning of the next end step, if any of those
//! cards remain exiled, return them to their owners' graveyards.
//! Exile Mnemonic Betrayal.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::MnemonicBetrayal
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(cards_in(
                Zone::Graveyard,
                &Players::EachOpponent,
                Filter::Any,
            )),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.any_mana().worded_this_turn(),
            ),
            delay_with(1, those()),
            exile(this()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&put_into_graveyard(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("every card left in exile goes back at the next end step")
                .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp])
                .hand(P0, &[Card::MnemonicBetrayal])
                .graveyard(P1, &[Prop::Instant, Prop::Flier])
                .actions(&[
                    ME.casts(Card::MnemonicBetrayal),
                    Resolve,
                    THEM.has_cards(Zone::Exile, 2),
                    ME.has(Zone::Exile, Card::MnemonicBetrayal, 1),
                    advance_to(2, TurnStep::Upkeep),
                    THEM.has(Zone::Graveyard, Prop::Instant, 1),
                    THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ]),
        ];
}
