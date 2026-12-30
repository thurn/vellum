// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldwardens' Gambit {6}{R}{R}
//! Sorcery
//!
//! Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
//! Create five 2/2 red Rebel creature tokens. They gain haste until end of turn. For each of those
//! tokens, you may attach an Equipment you control to it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static REBEL: CardDef = Token::RebelToken.card();

static AFFINITY_FOR_EQUIPMENT: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ]))));

pub static CARD: CardDef = Printed::GoldwardensGambit
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_EQUIPMENT),
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &REBEL, 5),
            // The outcome stays the tokens, which the next instruction reads.
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            // The Equipment all become attached at once, so what an earlier token took is no choice
            // for a later one.
            for_each_object(
                those(),
                &sequence(&[
                    may_choose(
                        you(),
                        permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Equipment),
                            Filter::Whose(&Players::You),
                            Filter::Not(&Filter::AttachedTo(&Objects::Those)),
                        ])),
                        Prompt::new(Purpose::AttachWhich).most(1),
                    ),
                    attach(those(), Objects::Each),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&REBEL]);
