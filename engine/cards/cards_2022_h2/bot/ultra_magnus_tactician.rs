// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultra Magnus, Tactician {4}{R}{G}{W}
//! Legendary Artifact Creature — Robot, 7/7
//!
//! More Than Meets the Eye {2}{R}{G}{W} (You may cast this card converted for {2}{R}{G}{W}.)
//! Ward {2}
//! Whenever Ultra Magnus attacks, you may put an artifact creature card from your hand onto the
//! battlefield tapped and attacking. If you do, convert Ultra Magnus at end of combat.
//!
//! Ultra Magnus, Armored Carrier
//! Legendary Artifact — Vehicle, 4/7
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Haste
//! Formidable — Whenever Ultra Magnus attacks, attacking creatures you control gain indestructible
//! until end of turn. If those creatures have total power 8 or greater, convert Ultra Magnus.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, KeywordEffect, PutOnto};

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{2}{R}{G}{W}"))];

const ATTACKERS: Objects = permanents(Filter::All(&[creature(), yours(), Filter::Attacking]));

pub static CARD: CardDef = card_with_shape(
    Card::UltraMagnusTactician,
    PrintedShape::UltraMagnusTactician,
    &[
        Printed::UltraMagnusTactician
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::ward(Cost::mana(mana("{2}"))),
                whenever_attacks(&sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(
                            Zone::Hand,
                            &you(),
                            Filter::All(&[Filter::Types(Types::ARTIFACT), creature()]),
                        ),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&PutOnto {
                        tapped: true,
                        attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                        ..onto_battlefield(those())
                    }),
                    if_then(Condition::Did, &delay_with(2, this())),
                ])),
                Ability::triggered(
                    &Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next(),
                )
                .effect(&Effect::Keyword(&KeywordEffect::Convert(Objects::Carried))),
            ])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])]),
        Printed::UltraMagnusArmoredCarrier
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::HASTE)
            .abilities(&[
                Ability::living_metal(),
                whenever_attacks(&sequence(&[
                    modify(
                        ATTACKERS,
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                    if_then(
                        Condition::Compare(
                            Amount::Power(those()),
                            Comparison::AtLeast,
                            Amount::Fixed(8),
                        ),
                        &Effect::Keyword(&KeywordEffect::Convert(this())),
                    ),
                ])),
            ])
            .flavor_words(&[FlavorWord::new(1, "Formidable")]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGNUS: &str = Card::UltraMagnusTactician;
    const CARRIER: &str = "Ultra Magnus, Armored Carrier";
    const THOPTER: &str = Card::Ornithopter;
    const WURM: &str = Card::CrawWurm;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ultra Magnus brings an attacker and converts, then has too little power")
            .battlefield(P0, &[MAGNUS])
            .hand(P0, &[THOPTER])
            .actions(&[
                ME.passes(),
                ME.attacks_with(MAGNUS),
                ME.picks_up_to(THOPTER),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(THOPTER, 1),
                THEM.life(13),
                ME.pt(CARRIER, 4, 7),
                advance_to(3, TurnStep::PrecombatMain),
                ME.passes(),
                ME.attacks_with(CARRIER),
                ME.done_attacking(),
                Resolve,
                ME.pt(CARRIER, 4, 7),
            ]),
        Scenario::new("Ultra Magnus converts when the attackers have 8 or more total power")
            .interaction(&[WURM])
            .battlefield(P0, &[MAGNUS, WURM])
            .hand(P0, &[THOPTER])
            .actions(&[
                ME.passes(),
                ME.attacks_with(MAGNUS),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(THOPTER),
                advance_to(3, TurnStep::PrecombatMain),
                ME.passes(),
                ME.attacks_with(CARRIER),
                ME.attacks_with(WURM),
                ME.done_attacking(),
                Resolve,
                ME.pt(MAGNUS, 7, 7),
            ]),
    ];
}
