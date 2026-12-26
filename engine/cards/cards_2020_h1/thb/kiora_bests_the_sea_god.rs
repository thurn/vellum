// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora Bests the Sea God {5}{U}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create an 8/8 blue Kraken creature token with hexproof.
//! II — Tap all nonland permanents target opponent controls. They don't untap during their
//! controller's next untap step.
//! III — Gain control of target permanent an opponent controls. Untap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kiora Bests the Sea God
static KRAKEN: CardDef = Token::KrakenToken.keywords(Keywords::HEXPROOF).card();

pub static CARD: CardDef = Printed::KioraBestsTheSeaGod
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &KRAKEN, 1)),
        Ability::chapter(2)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::Tap(permanents_controlled_by(
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                )),
                skip_next_untap(those()),
            ])),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::EachOpponent),
            ))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::Indefinite),
                Effect::Untap(target()),
            ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&KRAKEN]);
