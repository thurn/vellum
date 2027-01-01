// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit-Sister's Call {3}{W}{B}
//! Enchantment
//!
//! At the beginning of your end step, choose target permanent card in your graveyard. You may
//! sacrifice a permanent that shares a card type with the chosen card. If you do, return the chosen
//! card from your graveyard to the battlefield and it gains "If this permanent would leave the
//! battlefield, exile it instead of putting it anywhere else."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritSistersCall
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::SharesCardTypeWith(&target()), 1),
                ),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        return_to_battlefield(target()),
                        modify(those(), &[Modification::grant(0)], Duration::Indefinite),
                    ]),
                ),
            ])),
    ])
    .grants(&[Ability::replacing(&Replacement::THIS_LEAVES_EXILED)])
    .card();
