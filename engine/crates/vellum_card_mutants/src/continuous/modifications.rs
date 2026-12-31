//! Neighbours of [`Modification`]s in continuous effects.

use vellum_card::{
    Amount, ChosenKind, Colors, FlashbackCost, Keywords, Lends, Lent, LentFrom, ManaCost,
    Modification,
};

use super::super::{Neighbours, costs, leak, operands};

pub(super) fn modifications_of(modification: Modification) -> Neighbours<Modification> {
    use Modification as M;
    let mut out = Vec::new();
    let mut add = |m| out.push((format!("{m:?}"), m));
    match modification {
        M::AddTypes(types) | M::RemoveTypes(types) => add(M::SetTypes(types)),
        M::SetTypes(types) => add(M::AddTypes(types)),
        M::RemoveSubtype(subtype) => add(M::AddSubtype(subtype)),
        M::RemoveSupertypes(set) => add(M::AddSupertypes(set)),
        M::AddSubtypeWord(word) => add(M::SetSubtypeWord(word)),
        M::SetSubtypeWord(word) => add(M::AddSubtypeWord(word)),
        M::AddColorWords(words) => add(M::SetColorWords(words)),
        M::SetColorWords(words) => add(M::AddColorWords(words)),
        M::Chosen {
            kind:
                kind @ (ChosenKind::Color
                | ChosenKind::BasicLandType
                | ChosenKind::SecondBasicLandType
                | ChosenKind::CreatureType),
            set,
        } => add(M::Chosen { kind, set: !set }),
        // A loss beside a "can't have" of the same keywords does nothing, so only this one moves.
        M::CantHaveKeywords(keywords) => add(M::LoseKeywords(keywords)),
        M::LoseProtection => add(M::LoseWard),
        M::LoseWard => add(M::LoseProtection),
        M::LoseLandwalk => add(M::LoseKeywords(Keywords::ANY_LANDWALK)),
        // Plain banding too.
        M::LoseBandsWithOther => add(M::LoseKeywords(Keywords::BANDING)),
        M::LoseProtectionFrom(words) => {
            let colors = words.read(&vellum_card::Words::NONE);
            add(M::lose_protection_from(if colors == Colors::WHITE {
                Colors::BLACK
            } else {
                Colors::WHITE
            }));
        }
        M::ModifyPt(p, t) => {
            for p in costs::signed(p) {
                add(M::ModifyPt(p, t));
            }
            for t in costs::signed(t) {
                add(M::ModifyPt(p, t));
            }
        }
        // One more or less than 9999 looks the same on any battlefield a scenario sets up.
        M::ModifyPtLarge(p, t) => {
            add(M::ModifyPtLarge(-p, -t));
            add(M::ModifyPtLarge(t, p));
        }
        M::MultiplyPt { .. } => multiplied(modification, &mut add),
        M::DefinePt { power, toughness } => defined(power, toughness, &mut add),
        M::SetBasePt(p, t) => {
            for (_, p) in operands::amounts(*p) {
                add(M::SetBasePt(leak(p), t));
            }
            for (_, t) in operands::amounts(*t) {
                add(M::SetBasePt(p, leak(t)));
            }
        }
        M::SetBasePower(p) => {
            for (_, p) in operands::amounts(*p) {
                add(M::SetBasePower(leak(p)));
            }
        }
        M::SetBaseToughness(t) => {
            for (_, t) in operands::amounts(*t) {
                add(M::SetBaseToughness(leak(t)));
            }
        }
        M::ControlBy(player) => {
            for (_, player) in operands::players(*player) {
                add(M::ControlBy(leak(player)));
            }
        }
        M::AddProtection(from) => {
            for from in super::protections::other_qualities(from) {
                add(M::AddProtection(from));
            }
        }
        M::HexproofFromOwnColors => add(M::AddKeywords(Keywords::HEXPROOF)),
        M::GrantDredge(n) => {
            for n in super::super::costs::unsigned(n) {
                add(M::GrantDredge(n));
            }
        }
        M::GrantEscapeAt { mana, exile } => {
            add(M::GrantEscapeAt {
                mana: ManaCost {
                    generic: mana.generic + 1,
                    ..mana
                },
                exile,
            });
            add(M::GrantEscapeAt {
                mana,
                exile: exile - 1,
            });
        }
        M::GrantBeamMeUp { exclude_source } => {
            add(M::GrantBeamMeUp {
                exclude_source: !exclude_source,
            });
        }
        M::GrantMiracle(cost) => add(M::GrantMiracle(ManaCost {
            generic: cost.generic + 1,
            ..cost
        })),
        M::GrantMiracleReduced(less) => {
            add(M::GrantMiracleReduced(less.saturating_sub(1)));
            add(M::GrantMiracleReduced(less.saturating_add(1)));
        }
        M::GrantFlashback { cost } => {
            let other = match cost {
                FlashbackCost::ItsManaCost => FlashbackCost::Generic(0),
                FlashbackCost::Generic(n) => FlashbackCost::Generic(n + 1),
                FlashbackCost::Mana(cost) => FlashbackCost::Mana(ManaCost {
                    generic: cost.generic + 1,
                    ..cost
                }),
            };
            add(M::GrantFlashback { cost: other });
        }
        // Without the triggered abilities.
        M::Lend(lent) if lent.which.triggered() => add(M::Lend(leak(Lent {
            which: Lends::Activated,
            ..*lent
        }))),
        // As often as their costs can be paid.
        M::Lend(lent) if lent.which.once_each_turn() => add(M::Lend(leak(Lent {
            which: Lends::Activated,
            ..*lent
        }))),
        // Permanents that a neighbouring filter accepts, and their mana abilities too.
        M::Lend(lent) if !lent.which.mana() => {
            add(M::Lend(leak(Lent {
                which: Lends::Activated,
                ..*lent
            })));
            if let LentFrom::Battlefield(filter) = lent.from {
                for (_, filter) in super::filters(filter) {
                    add(M::Lend(leak(Lent {
                        from: LentFrom::Battlefield(filter),
                        ..*lent
                    })));
                }
            }
        }
        // Permanents that a neighbouring filter accepts: with the lender's own name, say. Or
        // other cards on top of the library.
        M::Lend(lent) => {
            if let LentFrom::LibraryTop(filter) = lent.from {
                for (_, filter) in super::filters(filter) {
                    add(M::Lend(leak(Lent {
                        from: LentFrom::LibraryTop(filter),
                        ..*lent
                    })));
                }
            }
            if let LentFrom::Battlefield(filter) = lent.from {
                for (_, filter) in super::filters(filter) {
                    add(M::Lend(leak(Lent {
                        from: LentFrom::Battlefield(filter),
                        ..*lent
                    })));
                }
            }
        }
        M::BorrowProtection(from) => {
            if let LentFrom::ExiledWithThis(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::ExiledWithThis(filter))));
                }
            } else if let LentFrom::Graveyards(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::Graveyards(filter))));
                }
            } else if let LentFrom::Exile(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::Exile(filter))));
                }
            } else if let LentFrom::Battlefield(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowProtection(leak(LentFrom::Battlefield(filter))));
                }
            }
        }
        M::StickerAbilities(on) => {
            for (_, on) in crate::operands::objects(*on) {
                add(M::StickerAbilities(leak(on)));
            }
        }
        M::BorrowColorProtection(&LentFrom::Battlefield(filter)) => {
            for (_, filter) in super::filters(filter) {
                add(M::BorrowColorProtection(leak(LentFrom::Battlefield(
                    filter,
                ))));
            }
        }
        M::BorrowKeywords { keywords, from } => {
            if let LentFrom::ExiledWithThis(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::ExiledWithThis(filter)),
                    });
                }
            } else if let LentFrom::Graveyards(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::Graveyards(filter)),
                    });
                }
            } else if let LentFrom::Exile(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::Exile(filter)),
                    });
                }
            } else if let LentFrom::Battlefield(filter) = *from {
                for (_, filter) in super::filters(filter) {
                    add(M::BorrowKeywords {
                        keywords,
                        from: leak(LentFrom::Battlefield(filter)),
                    });
                }
            }
        }
        M::ModifyPtBy {
            power,
            toughness,
            signs,
        } => {
            for (_, p) in operands::amounts(*power) {
                add(M::ModifyPtBy {
                    power: leak(p),
                    toughness,
                    signs,
                });
            }
            for (_, t) in operands::amounts(*toughness) {
                add(M::ModifyPtBy {
                    power,
                    toughness: leak(t),
                    signs,
                });
            }
        }
        _ => {}
    }
    out
}

/// A [`Modification::DefinePt`] with a neighbour of its power or of its toughness.
fn defined(
    power: Option<&'static Amount>,
    toughness: Option<&'static Amount>,
    add: &mut impl FnMut(Modification),
) {
    use Modification as M;
    if let Some(p) = power {
        for (_, p) in operands::amounts(*p) {
            add(M::DefinePt {
                power: Some(leak(p)),
                toughness,
            });
        }
    }
    if let Some(t) = toughness {
        for (_, t) in operands::amounts(*t) {
            add(M::DefinePt {
                power,
                toughness: Some(leak(t)),
            });
        }
    }
}

/// A [`Modification::MultiplyPt`] by one more or less, or of the other of power and toughness.
fn multiplied(modification: Modification, add: &mut impl FnMut(Modification)) {
    use Modification as M;
    let M::MultiplyPt {
        factor,
        power,
        toughness,
    } = modification
    else {
        return;
    };
    for factor in costs::unsigned(factor).filter(|factor| matches!(factor, 2 | 3)) {
        add(M::MultiplyPt {
            factor,
            power,
            toughness,
        });
    }
    for (power, toughness) in [(!power, toughness), (power, !toughness)] {
        if power || toughness {
            add(M::MultiplyPt {
                factor,
                power,
                toughness,
            });
        }
    }
}
