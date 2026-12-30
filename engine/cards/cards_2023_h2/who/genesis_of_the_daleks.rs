// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis of the Daleks {4}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Create a 3/3 black Dalek artifact creature token with menace for each lore counter
//! on Genesis of the Daleks.
//! IV — Target opponent faces a villainous choice — Destroy all Dalek creatures and each of your
//! opponents loses life equal to the total power of Daleks that died this turn, or destroy all
//! non-Dalek creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DALEK: CardDef = Token::DalekToken.keywords(Keywords::MENACE).card();

const DALEKS: Filter = Filter::Subtype(Subtype::Dalek);

pub static CARD: CardDef = Printed::GenesisOfTheDaleks
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&create_tokens_arriving(
            you(),
            &DALEK,
            Amount::Counters(Objects::This, CounterKind::Lore),
            Arrival::NONE,
        )),
        Ability::chapter(4)
            .target(&TargetSpec::opponent())
            .effect(&villainous_choice(
                target_player(),
                &[
                    sequence(&[
                        destroy(permanents(Filter::All(&[creature(), DALEKS]))),
                        Effect::LoseLife {
                            player: each_opponent(),
                            amount: Amount::PowerDiedThisTurn(&DALEKS),
                        },
                    ]),
                    destroy(permanents(Filter::All(&[Filter::Not(&DALEKS), creature()]))),
                ],
            )),
    ])
    .card()
    .creating(&[&DALEK]);
