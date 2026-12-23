//! What each material's shading costs per fragment, held to the limits under `materials` in
//! `data/client/gates.json` (docs/vellum-3d.md, "What is counted"). GPU time cannot be counted,
//! so the shader's work is: each material is shaded by a WGSL function named `shade_` and the
//! material, and this test parses the shader with naga, the compiler wgpu uses, and counts each
//! such function's texture samples and expressions. The fragment entry point's own counts are
//! added to every material's, since it runs for every fragment whatever the material.
//!
//! No Baseline material may take more than one texture sample per fragment.
//!
//! The Enhanced shader's lit materials, `shade_card_lit` and `shade_table_lit`, are counted as
//! `card_lit` and `table_lit` under `fs_lit`, which may take five samples: the face and four
//! taps of the shadow map. Unlit Enhanced materials, including `shade_particle` (`particle`),
//! run under `fs_unlit` and may take at most one texture sample and zero shadow-map lookups.
//! Each material's count adds every function it calls, transitively, and the work its fragment
//! entry point does for every fragment outside `shade_*` functions.
//!
//! The counts are printed as one line, `materials {...}`, which `just client gate --gpu` reads.

use std::collections::BTreeMap;

use std::collections::BTreeSet;

use naga::{Block, Expression, Function, Handle, Module, ShaderStage, Statement};
use serde_json::{Value, json};

const SHADER: &str = include_str!("../../src/shader.wgsl");
const ENHANCED: &str = vellum_render::ENHANCED_SHADER;
const VFX: &str = vellum_render::VFX_SHADER;
const GATES: &str = include_str!("../../../../../data/client/gates.json");
/// The most texture samples a Baseline material may take per fragment.
const MOST_SAMPLES: u64 = 1;
/// The most texture samples an Enhanced material may take per fragment.
const MOST_ENHANCED_SAMPLES: u64 = 5;
/// Procedural Enhanced VFX take no texture samples per fragment.
const MOST_VFX_SAMPLES: u64 = 0;
/// The Enhanced lit materials' functions, each with the name its counts go under.
const ENHANCED_LIT_MATERIALS: [(&str, &str); 2] = [
    ("shade_card_lit", "card_lit"),
    ("shade_table_lit", "table_lit"),
];
/// The Enhanced unlit materials counted under `fs_unlit`, each with the name its counts go under.
const ENHANCED_UNLIT_MATERIALS: [(&str, &str); 1] = [("shade_particle", "particle")];
/// All unlit shading functions dispatched by `fs_unlit`.
const ENHANCED_UNLIT_SHADERS: [&str; 8] = [
    "shade_contact_shadow",
    "shade_glow",
    "shade_streak",
    "shade_panel",
    "shade_glyph",
    "shade_icon",
    "shade_particle",
    "shade_box_shadow",
];
/// The procedural Enhanced VFX functions, each with the name its counts go under.
const VFX_MATERIALS: [(&str, &str); 69] = [
    ("shade_attacker_chevron", "vfx_chevron"),
    ("shade_blocker_shield", "vfx_shield"),
    ("shade_line_ribbon", "vfx_line_ribbon"),
    ("shade_line_head", "vfx_line_head"),
    ("shade_dashed_line_ribbon", "vfx_dashed_line_ribbon"),
    ("shade_double_chevron_head", "vfx_double_chevron_head"),
    ("shade_probe", "vfx_probe"),
    ("shade_counter_add", "vfx_counter_add"),
    ("shade_counter_add_neg", "vfx_counter_add_neg"),
    ("shade_amass", "vfx_amass"),
    ("shade_earthbend", "vfx_earthbend"),
    ("shade_counter_remove", "vfx_counter_remove"),
    ("shade_shield_add", "vfx_shield_add"),
    ("shade_shield_remove", "vfx_shield_remove"),
    ("shade_settle", "vfx_settle"),
    ("shade_highlight_shimmer", "vfx_highlight_shimmer"),
    ("shade_highlight_pop", "vfx_highlight_pop"),
    ("shade_mythic_arrival", "vfx_mythic_arrival"),
    ("shade_fire_burst", "vfx_fire_burst"),
    ("shade_fire_ring", "vfx_fire_ring"),
    ("shade_mana_birth", "vfx_mana_birth"),
    ("shade_mana_hit", "vfx_mana_hit"),
    ("shade_stack_enter", "vfx_stack_enter"),
    ("shade_stack_exit", "vfx_stack_exit"),
    ("shade_mythic_stack", "vfx_mythic_stack"),
    ("shade_mythic_stack_outro", "vfx_mythic_stack_outro"),
    ("shade_pt_plump", "vfx_pt_plump"),
    ("shade_choice_flash", "vfx_choice_flash"),
    ("shade_combat_hit", "vfx_combat_hit"),
    ("shade_bolt_birth", "vfx_bolt_birth"),
    ("shade_bolt", "vfx_bolt"),
    ("shade_bolt_hit", "vfx_bolt_hit"),
    ("shade_bounce", "vfx_bounce"),
    ("shade_transform_flare", "vfx_transform_flare"),
    ("shade_loyalty_up", "vfx_loyalty_up"),
    ("shade_loyalty_down", "vfx_loyalty_down"),
    ("shade_scry", "vfx_scry"),
    ("shade_scry_end", "vfx_scry_end"),
    ("shade_mill", "vfx_mill"),
    ("shade_mill_end", "vfx_mill_end"),
    ("shade_escape", "vfx_escape"),
    ("shade_shuffle", "vfx_shuffle"),
    ("shade_life_up", "vfx_life_up"),
    ("shade_life_loss", "vfx_life_loss"),
    ("shade_turn_frame", "vfx_turn_frame"),
    ("shade_decision_glow", "vfx_decision_glow"),
    ("shade_exile", "vfx_exile"),
    ("shade_death", "vfx_death"),
    ("shade_death_edge", "vfx_death_edge"),
    ("shade_result_banner", "vfx_result_banner"),
    ("shade_select_burst", "vfx_select_burst"),
    ("shade_ambient", "vfx_ambient"),
    ("shade_ambient_mote", "vfx_ambient_mote"),
    ("shade_summoning_sickness", "vfx_summoning_sickness"),
    ("shade_graveyard_wisps", "vfx_graveyard_wisps"),
    ("shade_exile_cast_wisps", "vfx_exile_cast_wisps"),
    ("shade_stack_copy", "vfx_stack_copy"),
    ("shade_defeat", "vfx_defeat"),
    ("shade_player_protection", "vfx_player_protection"),
    ("shade_warp", "vfx_warp"),
    ("shade_wind_rings", "vfx_wind_rings"),
    ("shade_art_loading", "vfx_art_loading"),
    ("shade_water_ring", "vfx_water_ring"),
    ("shade_water_wave", "vfx_water_wave"),
    ("shade_station_field", "vfx_station_field"),
    ("shade_station_unfold", "vfx_station_unfold"),
    ("shade_station_fill", "vfx_station_fill"),
    ("shade_scroll_burn", "vfx_scroll_burn"),
    ("shade_web", "vfx_web"),
];
/// The FNV-1a hash of `src/shader.wgsl`'s bytes. The Baseline shader is frozen by the Enhanced
/// tier, which reuses its functions and repeats its entry points; a deliberate change to it
/// updates this constant in the same commit, after checking that the Enhanced shader still
/// matches it.
const BASELINE_SHADER_HASH: u64 = 0xd9bd_04ad_3244_de70;

/// A material's counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Cost {
    samples: u64,
    expressions: u64,
}

fn cost(function: &Function) -> Cost {
    let samples = function
        .expressions
        .iter()
        .filter(|(_, expression)| {
            matches!(
                expression,
                Expression::ImageSample { .. } | Expression::ImageLoad { .. }
            )
        })
        .count();
    Cost {
        samples: samples as u64,
        expressions: function.expressions.len() as u64,
    }
}

/// Each material's cost, by the name after `shade_`.
fn costs(source: &str) -> BTreeMap<String, Cost> {
    let module = naga::front::wgsl::parse_str(source).expect("the shader parses");
    let entry = module
        .entry_points
        .iter()
        .find(|entry| entry.stage == ShaderStage::Fragment)
        .expect("the shader has a fragment entry point");
    let own = cost(&entry.function);
    module
        .functions
        .iter()
        .filter_map(|(_, function)| {
            let material = function.name.as_deref()?.strip_prefix("shade_")?;
            let Cost {
                samples,
                expressions,
            } = cost(function);
            Some((
                material.to_owned(),
                Cost {
                    samples: samples + own.samples,
                    expressions: expressions + own.expressions,
                },
            ))
        })
        .collect()
}

/// The functions `function` calls, directly.
fn callees(function: &Function) -> Vec<Handle<Function>> {
    fn walk(block: &Block, found: &mut Vec<Handle<Function>>) {
        for statement in block {
            match statement {
                Statement::Call { function, .. } => found.push(*function),
                Statement::Block(inner) => walk(inner, found),
                Statement::If { accept, reject, .. } => {
                    walk(accept, found);
                    walk(reject, found);
                }
                Statement::Switch { cases, .. } => {
                    for case in cases {
                        walk(&case.body, found);
                    }
                }
                Statement::Loop {
                    body, continuing, ..
                } => {
                    walk(body, found);
                    walk(continuing, found);
                }
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    walk(&function.body, &mut found);
    found
}

/// The cost of `start` and of every function it calls, transitively, each counted once, leaving
/// out the callees `skip` accepts.
fn transitive(module: &Module, start: &Function, skip: &dyn Fn(&Function) -> bool) -> Cost {
    let mut total = cost(start);
    let mut seen = BTreeSet::new();
    let mut next = callees(start);
    while let Some(handle) = next.pop() {
        let function = &module.functions[handle];
        if skip(function) || !seen.insert(handle) {
            continue;
        }
        let Cost {
            samples,
            expressions,
        } = cost(function);
        total.samples += samples;
        total.expressions += expressions;
        next.extend(callees(function));
    }
    total
}

/// The Enhanced materials' costs, by the names in `ENHANCED_LIT_MATERIALS` and
/// `ENHANCED_UNLIT_MATERIALS`.
fn enhanced_costs(source: &str) -> BTreeMap<String, Cost> {
    let module = naga::front::wgsl::parse_str(source).expect("the Enhanced shader parses");
    let material = |function: &Function| {
        function
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("shade_"))
    };
    let mut out = BTreeMap::new();
    for (entry_name, materials) in [
        ("fs_lit", ENHANCED_LIT_MATERIALS.as_slice()),
        ("fs_unlit", ENHANCED_UNLIT_MATERIALS.as_slice()),
    ] {
        let entry = module
            .entry_points
            .iter()
            .find(|entry| entry.name == entry_name)
            .unwrap_or_else(|| panic!("the Enhanced shader has `{entry_name}`"));
        let own = transitive(&module, &entry.function, &material);
        for &(function, name) in materials {
            let (_, found) = module
                .functions
                .iter()
                .find(|(_, f)| f.name.as_deref() == Some(function))
                .unwrap_or_else(|| panic!("the Enhanced shader has `{function}`"));
            let cost = transitive(&module, found, &|_| false);
            out.insert(
                name.to_owned(),
                Cost {
                    samples: cost.samples + own.samples,
                    expressions: cost.expressions + own.expressions,
                },
            );
        }
    }
    out
}

/// The screen passes for bounded backdrop filtering. The blur shares bloom's two directions:
/// the shader reads a centre texel and at most 15 pairs.
const BACKDROP_PASSES: [(&str, u64); 3] = [("downsample", 1), ("blur", 31), ("composite_panel", 2)];

fn backdrop_costs() -> BTreeMap<String, Cost> {
    let screen = include_str!("../../src/screen.wgsl");
    let backdrop = format!("{screen}{}", include_str!("../../src/panel_blur.wgsl"));
    let bloom = format!("{screen}{}", include_str!("../../src/enhanced/bloom.wgsl"));
    let backdrop = naga::front::wgsl::parse_str(&backdrop).expect("the backdrop shader parses");
    let bloom = naga::front::wgsl::parse_str(&bloom).expect("the bloom shader parses");
    BACKDROP_PASSES
        .into_iter()
        .map(|(name, _)| {
            let module = if name == "blur" { &bloom } else { &backdrop };
            let entry = module
                .entry_points
                .iter()
                .find(|entry| entry.name == name)
                .expect("the backdrop's fragment entry point exists");
            let mut cost = transitive(module, &entry.function, &|_| false);
            if name == "blur" {
                // Two of the three sample sites run inside the loop.
                cost.samples = (cost.samples - 1) * 15 + 1;
            }
            (name.to_owned(), cost)
        })
        .collect()
}

/// The procedural Enhanced VFX materials' costs, by the names in `VFX_MATERIALS`.
fn vfx_costs(source: &str) -> BTreeMap<String, Cost> {
    let module = naga::front::wgsl::parse_str(source).expect("the VFX shader parses");
    let entry = module
        .entry_points
        .iter()
        .find(|entry| entry.name == "fs_vfx")
        .expect("the VFX shader has `fs_vfx`");
    let material = |function: &Function| {
        function
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("shade_"))
    };
    let own = transitive(&module, &entry.function, &material);
    VFX_MATERIALS
        .iter()
        .map(|&(function, name)| {
            let (_, found) = module
                .functions
                .iter()
                .find(|(_, f)| f.name.as_deref() == Some(function))
                .unwrap_or_else(|| panic!("the VFX shader has `{function}`"));
            let cost = transitive(&module, found, &|_| false);
            (
                name.to_owned(),
                Cost {
                    samples: cost.samples + own.samples,
                    expressions: cost.expressions + own.expressions,
                },
            )
        })
        .collect()
}

/// The lit pass samples bloom once. A shadow lookup reads two depths
/// before filtering the shadow map with twelve comparison taps.
const MENU_PASSES: [(&str, &str, u64); 4] = [
    ("fs", "menu", 0),
    ("cast_shadow", "menu_shadow", 0),
    ("emit", "menu_emission", 0),
    ("shade", "menu_lit", 15),
];

fn menu_costs() -> BTreeMap<String, Cost> {
    let source = concat!(
        include_str!("../../src/menu.wgsl"),
        include_str!("../../src/enhanced/menu.wgsl"),
    );
    let module = naga::front::wgsl::parse_str(source).expect("the menu shader parses");
    MENU_PASSES
        .into_iter()
        .map(|(entry, name, _)| {
            let fragment = module
                .entry_points
                .iter()
                .find(|f| f.name == entry)
                .expect("the menu pass has a fragment entry point");
            let mut cost = transitive(&module, &fragment.function, &|_| false);
            if entry == "shade" {
                // Naga counts the loop body once. Count the other eleven taps.
                assert!(source.contains("i < 12;"));
                assert_eq!(source.matches("visibility(s,").count(), 1);
                cost.samples += 11;
            }
            (name.to_owned(), cost)
        })
        .collect()
}

/// The most texture samples the material counted under `name` may take per fragment.
fn most_samples(name: &str) -> u64 {
    if let Some((_, _, samples)) = MENU_PASSES.iter().find(|(_, pass, _)| *pass == name) {
        return *samples;
    }
    if let Some((_, samples)) = BACKDROP_PASSES.iter().find(|(pass, _)| *pass == name) {
        return *samples;
    }
    if VFX_MATERIALS.iter().any(|&(_, vfx)| vfx == name) {
        return MOST_VFX_SAMPLES;
    }
    if ENHANCED_LIT_MATERIALS
        .iter()
        .any(|&(_, enhanced)| enhanced == name)
    {
        MOST_ENHANCED_SAMPLES
    } else {
        MOST_SAMPLES
    }
}

#[test]
fn each_material_is_within_its_limits() {
    let mut costs = costs(SHADER);
    assert!(!costs.is_empty(), "the shader has no `shade_` functions");
    costs.extend(enhanced_costs(ENHANCED));
    costs.extend(vfx_costs(VFX));
    costs.extend(backdrop_costs());
    costs.extend(menu_costs());
    assert!(!costs.is_empty(), "the shader has no `shade_` functions");
    let printed: BTreeMap<_, _> = costs
        .iter()
        .map(|(name, cost)| {
            (
                name.clone(),
                json!({ "samples": cost.samples, "expressions": cost.expressions }),
            )
        })
        .collect();
    println!("materials {}", json!(printed));

    let gates: Value = serde_json::from_str(GATES).expect("gates.json is JSON");
    let limits = &gates["materials"];
    let mut faults = Vec::new();
    for (name, cost) in &costs {
        let most = most_samples(name);
        if cost.samples > most {
            faults.push(format!(
                "{name} takes {} texture samples per fragment; it may take {most}",
                cost.samples
            ));
        }
        for (key, value) in [("samples", cost.samples), ("expressions", cost.expressions)] {
            match limits[name][key].as_u64() {
                None => faults.push(format!(
                    "{name}: {key} is {value} with no limit under materials.{name}.{key}; \
                     set a limit in data/client/gates.json"
                )),
                Some(limit) if value > limit => {
                    faults.push(format!("{name}: {key} is {value}, over its limit {limit}"));
                }
                Some(_) => {}
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The count sees a sample taken inside a material's function, and adds the entry point's.
#[test]
fn a_second_sample_in_a_material_is_counted() {
    let before = costs(SHADER)["card"];
    let planted = SHADER.replacen(
        "fn shade_card(face: vec4<f32>, mesh_uv: vec2<f32>, tint: vec4<f32>, params: vec4<f32>) -> vec4<f32> {",
        "fn shade_card(face: vec4<f32>, mesh_uv: vec2<f32>, tint: vec4<f32>, params: vec4<f32>) -> vec4<f32> {\n    \
         let again = textureSample(pictures, picture_sampler, vec2<f32>(0.0), 0);",
        1,
    );
    assert_ne!(planted, SHADER, "the planted line found `shade_card`");
    let after = costs(&planted)["card"];
    assert_eq!(after.samples, before.samples + 1);
    assert!(after.samples > MOST_SAMPLES);
}

/// The Enhanced count adds the samples of a function a material calls, and of one `fs_lit`
/// calls for every fragment.
#[test]
fn the_enhanced_count_follows_calls() {
    let before = enhanced_costs(ENHANCED);
    let sample = "textureSample(pictures, picture_sampler, vec2<f32>(0.0), 0)";
    let planted = ENHANCED.replacen(
        "    let color = shade_card(face, mesh_uv, tint, params);",
        "    let color = shade_card(face, mesh_uv, tint, params) + extra();",
        1,
    ) + &format!("\nfn extra() -> vec4<f32> {{ return {sample}; }}\n");
    let after = enhanced_costs(&planted);
    assert_eq!(after["card_lit"].samples, before["card_lit"].samples + 1);
    assert_eq!(after["table_lit"], before["table_lit"]);
    let shadowed = ENHANCED.replacen(
        "fn lit_by_key(light_position: vec4<f32>) -> f32 {",
        &format!("fn lit_by_key(light_position: vec4<f32>) -> f32 {{\n    let tap = {sample};"),
        1,
    );
    assert_ne!(shadowed, ENHANCED, "the planted line found `lit_by_key`");
    let after = enhanced_costs(&shadowed);
    for (_, name) in ENHANCED_LIT_MATERIALS {
        assert_eq!(after[name].samples, before[name].samples + 1, "{name}");
    }
    for (_, name) in ENHANCED_UNLIT_MATERIALS {
        assert_eq!(after[name], before[name], "{name}");
    }
}

/// Unlit Enhanced materials run in `fs_unlit` (with `vs`) and take zero shadow-map lookups
/// and at most one picture sample per fragment, while `fs_lit` dispatches only `TABLE` and `CARD`.
#[test]
fn unlit_enhanced_materials_take_no_shadow_samples() {
    let module = naga::front::wgsl::parse_str(ENHANCED).expect("the Enhanced shader parses");
    let entry = |name: &str| {
        module
            .entry_points
            .iter()
            .find(|e| e.name == name)
            .unwrap_or_else(|| panic!("the Enhanced shader has `{name}`"))
    };
    let fs_lit = entry("fs_lit");
    let fs_unlit = entry("fs_unlit");
    let vs = entry("vs");

    let direct_shades = |func: &Function| -> BTreeSet<String> {
        callees(func)
            .into_iter()
            .filter_map(|handle| {
                let name = module.functions[handle].name.as_deref()?;
                name.starts_with("shade_").then(|| name.to_owned())
            })
            .collect()
    };
    let lit_shades = direct_shades(&fs_lit.function);
    let expected_lit: BTreeSet<String> = ENHANCED_LIT_MATERIALS
        .iter()
        .map(|&(f, _)| f.to_owned())
        .collect();
    assert_eq!(
        lit_shades, expected_lit,
        "`fs_lit` should dispatch only lit materials"
    );

    let unlit_shades = direct_shades(&fs_unlit.function);
    let expected_unlit: BTreeSet<String> = ENHANCED_UNLIT_SHADERS
        .iter()
        .map(|&f| f.to_owned())
        .collect();
    assert_eq!(
        unlit_shades, expected_unlit,
        "`fs_unlit` should dispatch all unlit materials"
    );

    // Collect every function reachable from a starting function and verify zero depth-comparison
    // samples and zero references to shadow/lit globals.
    let check_no_shadow_or_lit = |label: &str, start: &Function| {
        let mut seen = BTreeSet::new();
        let mut queue = callees(start);
        let check_fn = |func: &Function| {
            for (_, expr) in func.expressions.iter() {
                if let Expression::ImageSample {
                    depth_ref: Some(_), ..
                } = expr
                {
                    panic!("{label} performs a depth/shadow-map sample");
                }
                if let Expression::GlobalVariable(var) = *expr
                    && let Some(name) = module.global_variables[var].name.as_deref()
                    && matches!(name, "shadow_map" | "shadow_sampler" | "lit")
                {
                    panic!("{label} references `{name}`");
                }
            }
        };
        check_fn(start);
        while let Some(handle) = queue.pop() {
            if seen.insert(handle) {
                let func = &module.functions[handle];
                check_fn(func);
                queue.extend(callees(func));
            }
        }
    };
    check_no_shadow_or_lit("vs", &vs.function);
    check_no_shadow_or_lit("fs_unlit", &fs_unlit.function);

    // Each unlit material in `fs_unlit` takes at most one texture sample in total.
    let material = |f: &Function| {
        f.name
            .as_deref()
            .is_some_and(|name| name.starts_with("shade_"))
    };
    let unlit_own = transitive(&module, &fs_unlit.function, &material);
    assert!(
        unlit_own.samples <= MOST_SAMPLES,
        "fs_unlit own samples {} > {MOST_SAMPLES}",
        unlit_own.samples
    );
    for shader in ENHANCED_UNLIT_SHADERS {
        let (_, found) = module
            .functions
            .iter()
            .find(|(_, f)| f.name.as_deref() == Some(shader))
            .unwrap_or_else(|| panic!("the Enhanced shader has `{shader}`"));
        let mat_cost = transitive(&module, found, &|_| false);
        assert_eq!(
            mat_cost.samples, 0,
            "{shader} should not take additional texture samples"
        );
        assert!(
            unlit_own.samples + mat_cost.samples <= MOST_SAMPLES,
            "{shader} total samples {} > {MOST_SAMPLES}",
            unlit_own.samples + mat_cost.samples
        );
    }
}

/// FNV-1a, 64 bits.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[test]
fn the_baseline_shader_does_not_change() {
    assert_eq!(
        fnv1a(SHADER.as_bytes()),
        BASELINE_SHADER_HASH,
        "src/shader.wgsl changed; the Enhanced tier reuses it (see BASELINE_SHADER_HASH)"
    );
}
