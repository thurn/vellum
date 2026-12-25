// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan Vol {2}{R}{G}
//! Legendary Planeswalker — Sarkhan, loyalty 4
//!
//! +1: Creatures you control get +1/+1 and gain haste until end of turn.
//! −2: Gain control of target creature until end of turn. Untap that creature. It gains haste until
//! end of turn.
//! −6: Create five 4/4 red Dragon creature tokens with flying.
// End of the generated card header.
// Provisional (unread c7005a2212ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sarkhan Vol
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SarkhanVol
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-6)).effect(&create_tokens(you(), &DRAGON, 5)),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card()
    .creating(&[&DRAGON]);
