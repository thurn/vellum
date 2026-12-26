// Generated from the card store by `just card header`: notes go below the end marker.
//! The Kami War {1}{W}{U}{B}{R}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Exile target nonland permanent an opponent controls.
//! II — Return up to one other target nonland permanent to its owner's hand. Then each opponent
//! discards a card.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! O-Kagachi Made Manifest
//! Enchantment Creature — Dragon Spirit, 6/6
//!
//! O-Kagachi Made Manifest is all colors.
//! Flying, trample
//! Whenever this creature attacks, defending player chooses a nonland card in your graveyard.
//! Return that card to your hand. This creature gets +X/+0 until end of turn, where X is the mana
//! value of that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TheKamiWar,
    PrintedShape::TheKamiWar,
    &[
        Printed::TheKamiWar.abilities(&[
            Ability::chapter(1)
                .target(&TargetSpec::permanent(Filter::All(&[
                    nonland(),
                    Filter::Whose(&Players::EachOpponent),
                ])))
                .effect(&exile(target())),
            Ability::chapter(2)
                .target(&const { TargetSpec::up_to(1, TargetKind::Permanent, nonland()).other() })
                .effect(&sequence(&[
                    return_to_hand(target()),
                    discard(each_opponent(), 1),
                ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::OKagachiMadeManifest
            .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[Modification::SetColors(Colors::ALL)],
                }),
                Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
                    choose(
                        defending_player(),
                        cards_in(Zone::Graveyard, &Players::You, nonland()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    return_to_hand(those()),
                    modify(
                        this(),
                        &[Modification::plus_pt_by(
                            &Amount::ManaValue(Objects::Those),
                            &Amount::Fixed(0),
                        )],
                        Duration::EndOfTurn,
                    ),
                ])),
            ]),
    ],
);
