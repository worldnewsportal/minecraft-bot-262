use mod_api::{
    self, BlockKey, BlockState, BreakBlockEvent, ConfigEvent, ConfigKind, ConfigSnapshot,
    ConfigSpec, Flow, Hand, Host, Hooks, Identifier, ItemKey, LevelRef,
    RegistrationContext, Registrar, ServerHost, TagKey,
};
use serde::Deserialize;
use std::{
    collections::{HashSet, VecDeque},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, RwLock,
    },
};

const DEFAULT_CONFIG: &str = r##"
enabled = true
enable_vein_mining = true
enable_tree_felling = true
require_sneak = true
require_correct_tool_for_drops = true
break_leaves = true
drops_to_inventory = false
max_extra_range = 4.5
max_tree_range = 24.0
tool_durability_reserve = 2
adjacency = 26
max_ore_blocks = 64
max_tree_logs = 128
max_leaf_blocks = 192
leaf_radius = 4
deny_blocks = []
deny_tags = []

[[vein_groups]]
name = "coal"
blocks = ["minecraft:coal_ore", "minecraft:deepslate_coal_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "iron"
blocks = ["minecraft:iron_ore", "minecraft:deepslate_iron_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "copper"
blocks = ["minecraft:copper_ore", "minecraft:deepslate_copper_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "gold"
blocks = ["minecraft:gold_ore", "minecraft:deepslate_gold_ore", "minecraft:nether_gold_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "redstone"
blocks = ["minecraft:redstone_ore", "minecraft:deepslate_redstone_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "lapis"
blocks = ["minecraft:lapis_ore", "minecraft:deepslate_lapis_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "diamond"
blocks = ["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "emerald"
blocks = ["minecraft:emerald_ore", "minecraft:deepslate_emerald_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "nether_quartz"
blocks = ["minecraft:nether_quartz_ore"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "ancient_debris"
blocks = ["minecraft:ancient_debris"]
tags = []
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[vein_groups]]
name = "tagged_modded_ores"
blocks = []
tags = ["c:ores"]
tools = ["#minecraft:pickaxes", "#c:tools/pickaxes"]
adjacency = 26
max_blocks = 64

[[tree_groups]]
name = "oak"
logs = ["minecraft:oak_log", "minecraft:oak_wood", "minecraft:stripped_oak_log", "minecraft:stripped_oak_wood"]
leaves = ["minecraft:oak_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "spruce"
logs = ["minecraft:spruce_log", "minecraft:spruce_wood", "minecraft:stripped_spruce_log", "minecraft:stripped_spruce_wood"]
leaves = ["minecraft:spruce_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "birch"
logs = ["minecraft:birch_log", "minecraft:birch_wood", "minecraft:stripped_birch_log", "minecraft:stripped_birch_wood"]
leaves = ["minecraft:birch_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "jungle"
logs = ["minecraft:jungle_log", "minecraft:jungle_wood", "minecraft:stripped_jungle_log", "minecraft:stripped_jungle_wood"]
leaves = ["minecraft:jungle_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "acacia"
logs = ["minecraft:acacia_log", "minecraft:acacia_wood", "minecraft:stripped_acacia_log", "minecraft:stripped_acacia_wood"]
leaves = ["minecraft:acacia_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "dark_oak"
logs = ["minecraft:dark_oak_log", "minecraft:dark_oak_wood", "minecraft:stripped_dark_oak_log", "minecraft:stripped_dark_oak_wood"]
leaves = ["minecraft:dark_oak_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "mangrove"
logs = ["minecraft:mangrove_log", "minecraft:mangrove_wood", "minecraft:stripped_mangrove_log", "minecraft:stripped_mangrove_wood", "minecraft:mangrove_roots", "minecraft:muddy_mangrove_roots"]
leaves = ["minecraft:mangrove_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "cherry"
logs = ["minecraft:cherry_log", "minecraft:cherry_wood", "minecraft:stripped_cherry_log", "minecraft:stripped_cherry_wood"]
leaves = ["minecraft:cherry_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "pale_oak"
logs = ["minecraft:pale_oak_log", "minecraft:pale_oak_wood", "minecraft:stripped_pale_oak_log", "minecraft:stripped_pale_oak_wood"]
leaves = ["minecraft:pale_oak_leaves"]
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "crimson"
logs = ["minecraft:crimson_stem", "minecraft:crimson_hyphae", "minecraft:stripped_crimson_stem", "minecraft:stripped_crimson_hyphae"]
leaves = []
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128

[[tree_groups]]
name = "warped"
logs = ["minecraft:warped_stem", "minecraft:warped_hyphae", "minecraft:stripped_warped_stem", "minecraft:stripped_warped_hyphae"]
leaves = []
tools = ["#minecraft:axes", "#c:tools/axes"]
adjacency = 26
max_logs = 128
"##;

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
struct Settings {
    enabled: bool,
    enable_vein_mining: bool,
    enable_tree_felling: bool,
    require_sneak: bool,
    require_correct_tool_for_drops: bool,
    break_leaves: bool,
    drops_to_inventory: bool,
    max_extra_range: f64,
    max_tree_range: f64,
    tool_durability_reserve: u32,
    adjacency: u8,
    max_ore_blocks: usize,
    max_tree_logs: usize,
    max_leaf_blocks: usize,
    leaf_radius: usize,
    deny_blocks: Vec<String>,
    deny_tags: Vec<String>,
    vein_groups: Vec<VeinGroup>,
    tree_groups: Vec<TreeGroup>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            enable_vein_mining: true,
            enable_tree_felling: true,
            require_sneak: true,
            require_correct_tool_for_drops: true,
            break_leaves: true,
            drops_to_inventory: false,
            max_extra_range: 4.5,
            max_tree_range: 24.0,
            tool_durability_reserve: 2,
            adjacency: 26,
            max_ore_blocks: 64,
            max_tree_logs: 128,
            max_leaf_blocks: 192,
            leaf_radius: 4,
            deny_blocks: Vec::new(),
            deny_tags: Vec::new(),
            vein_groups: Vec::new(),
            tree_groups: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
struct VeinGroup {
    name: String,
    #[serde(default)]
    blocks: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    tools: Vec<String>,
    adjacency: Option<u8>,
    max_blocks: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
struct TreeGroup {
    name: String,
    #[serde(default)]
    logs: Vec<String>,
    #[serde(default)]
    leaves: Vec<String>,
    #[serde(default)]
    tools: Vec<String>,
    adjacency: Option<u8>,
    max_logs: Option<usize>,
}

#[derive(Clone, Copy)]
enum BlockSelector {
    OwnedId(usize),
    Tag(TagKey<BlockKey>),
}

#[derive(Clone, Copy)]
enum ItemSelector {
    OwnedId(usize),
    Tag(TagKey<ItemKey>),
}

struct CompiledBlockSelectors {
    ids: Vec<String>,
    selectors: Vec<BlockSelector>,
}

struct CompiledItemSelectors {
    ids: Vec<String>,
    selectors: Vec<ItemSelector>,
}

impl CompiledBlockSelectors {
    fn new(host: &dyn Host, values: impl IntoIterator<Item = String>) -> Self {
        let mut ids = Vec::new();
        let mut selectors = Vec::new();
        for raw in values {
            if let Some(tag_name) = raw.strip_prefix('#') {
                if let Ok(id) = Identifier::parse(tag_name) {
                    if let Some(tag) = host.tags().key(&id) {
                        selectors.push(BlockSelector::Tag(tag.typed::<BlockKey>()));
                    }
                }
            } else if Identifier::parse(&raw).is_ok() {
                let index = ids.len();
                ids.push(raw);
                selectors.push(BlockSelector::OwnedId(index));
            }
        }
        Self { ids, selectors }
    }

    fn matches(&self, host: &dyn Host, state: BlockState) -> bool {
        let block = state.block();
        self.selectors.iter().any(|selector| match selector {
            BlockSelector::OwnedId(index) => self.ids.get(*index).is_some_and(|id| block.id(host) == Some(id.as_str())),
            BlockSelector::Tag(tag) => block.is_in_tag(host.tags(), *tag) == Some(true),
        })
    }
}

impl CompiledItemSelectors {
    fn new(host: &dyn Host, values: &[String]) -> Self {
        let mut ids = Vec::new();
        let mut selectors = Vec::new();
        for raw in values {
            if let Some(tag_name) = raw.strip_prefix('#') {
                if let Ok(id) = Identifier::parse(tag_name) {
                    if let Some(tag) = host.tags().key(&id) {
                        selectors.push(ItemSelector::Tag(tag.typed::<ItemKey>()));
                    }
                }
            } else if Identifier::parse(raw).is_ok() {
                let index = ids.len();
                ids.push(raw.clone());
                selectors.push(ItemSelector::OwnedId(index));
            }
        }
        Self { ids, selectors }
    }

    fn matches(&self, host: &dyn Host, item: ItemKey) -> bool {
        self.selectors.iter().any(|selector| match selector {
            ItemSelector::OwnedId(index) => self.ids.get(*index).is_some_and(|id| item.id(host) == Some(id.as_str())),
            ItemSelector::Tag(tag) => item.is_in_tag(host.tags(), *tag) == Some(true),
        })
    }
}

#[derive(Clone, Copy)]
struct Target {
    pos: [i32; 3],
    state: BlockState,
    is_leaf: bool,
}

struct BusyGuard<'a>(&'a AtomicBool);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

struct VeinWood {
    settings: Arc<RwLock<Settings>>,
    busy: AtomicBool,
}

impl Default for VeinWood {
    fn default() -> Self {
        Self {
            settings: Arc::new(RwLock::new(Settings::default())),
            busy: AtomicBool::new(false),
        }
    }
}

#[mod_api::sunrise_mod]
impl Hooks for VeinWood {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        let settings = Arc::clone(&self.settings);
        let spec = ConfigSpec::new(ConfigKind::Server, DEFAULT_CONFIG)
            .file("veinwood/veinwood.toml");

        if let Err(error) = registrar.register_config(
            spec,
            Some(Arc::new(
                move |event: ConfigEvent<'_>, snapshot: &ConfigSnapshot| {
                    match event {
                        ConfigEvent::Loading(_) | ConfigEvent::Reloading(_) => {
                            let mut parsed: Settings = toml::from_str(&snapshot.text)
                                .map_err(|error| format!("veinwood.toml: {error}"))?;
                            parsed.max_extra_range = if parsed.max_extra_range.is_finite() {
                                parsed.max_extra_range.clamp(0.0, 6.0)
                            } else {
                                4.5
                            };
                            parsed.max_tree_range = if parsed.max_tree_range.is_finite() { parsed.max_tree_range.clamp(4.0, 32.0) } else { 24.0 };
                            parsed.adjacency = valid_adjacency(parsed.adjacency);
                            parsed.max_ore_blocks = parsed.max_ore_blocks.clamp(1, 256);
                            parsed.max_tree_logs = parsed.max_tree_logs.clamp(1, 512);
                            parsed.max_leaf_blocks = parsed.max_leaf_blocks.clamp(0, 512);
                            parsed.leaf_radius = parsed.leaf_radius.clamp(0, 8);
                            *settings.write().unwrap_or_else(|e| e.into_inner()) = parsed;
                        }
                        ConfigEvent::Unloading(_) => {
                            *settings.write().unwrap_or_else(|e| e.into_inner()) = Settings::default();
                        }
                        _ => {}
                    }
                    Ok(())
                },
            )),
        ) {
            log::error!("VeinWood: could not register config: {error}");
        }
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }

        if self.busy.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            return Flow::Continue;
        }
        let _busy = BusyGuard(&self.busy);

        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        if !settings.enabled {
            return Flow::Continue;
        }

        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };

        let entity = player.entity();
        if settings.require_sneak && !entity.is_shift_key_down(host).unwrap_or(false) {
            return Flow::Continue;
        }

        let Some(level) = player.level(host) else {
            return Flow::Continue;
        };

        let origin = event.pos;
        let origin_state = event.state;

        // Ask the normal break listeners before touching extras. The initiating click itself
        // remains in the game's ordinary path after this hook returns.
        if player.break_canceled(host, origin) != Some(false) {
            return Flow::Continue;
        }

        let Some(eye) = entity.eye_position(host) else {
            return Flow::Continue;
        };

        let deny_values = settings
            .deny_blocks
            .iter()
            .cloned()
            .chain(settings.deny_tags.iter().map(|tag| format!("#{tag}")));
        let denied = CompiledBlockSelectors::new(host, deny_values);
        if denied.matches(host, origin_state) {
            return Flow::Continue;
        }

        let Some((held_item, held_damage)) = host
            .living(entity)
            .and_then(|living| living.with_hand_item(host, Hand::Main, |stack| (stack.item(), stack.damage())))
        else {
            return Flow::Continue;
        };

        let mut targets = None;
        if settings.enable_tree_felling {
            targets = find_tree_targets(host, level, origin, origin_state, eye, held_item, &settings, &denied);
        }
        if targets.is_none() && settings.enable_vein_mining {
            targets = find_vein_targets(host, level, origin, origin_state, eye, held_item, &settings, &denied);
        }

        let Some(mut targets) = targets else {
            return Flow::Continue;
        };
        if targets.len() < 2 {
            return Flow::Continue;
        }

        let max_damage = host.max_damage(held_item).unwrap_or(0);
        if max_damage > 0 {
            let remaining = max_damage.saturating_sub(held_damage);
            let safe_total = remaining.saturating_sub(settings.tool_durability_reserve) as usize;
            let safe_extra = safe_total.saturating_sub(1);
            targets.truncate(1 + safe_extra);
        }
        if targets.len() < 2 {
            return Flow::Continue;
        }

        // Do not manually break the origin. Later break listeners still receive the user's
        // actual click, while every extra block gets its own normal player-break hooks.
        for target in targets.into_iter().skip(1) {
            if !within_range(eye, target.pos, settings.max_extra_range) {
                continue;
            }

            let Some(current) = level.block_state(host, target.pos) else {
                continue;
            };
            if current != target.state || denied.matches(host, current) {
                continue;
            }

            if player.break_canceled(host, target.pos) != Some(false) {
                continue;
            }

            if player.destroy_progress(host, level, target.pos, current).unwrap_or(0.0) <= 0.0 {
                continue;
            }

            if settings.require_correct_tool_for_drops
                && !target.is_leaf
                && player.has_correct_tool_for_drops(host, level, target.pos, current) != Some(true)
            {
                continue;
            }

            let _removed = player.destroy_block(host, target.pos, settings.drops_to_inventory);
        }

        Flow::Continue
    }
}

fn valid_adjacency(value: u8) -> u8 {
    match value {
        6 | 18 | 26 => value,
        _ => 26,
    }
}

fn adjacency_offsets(adjacency: u8) -> Vec<[i32; 3]> {
    let adjacency = valid_adjacency(adjacency);
    let mut offsets = Vec::with_capacity(26);
    for x in -1_i32..=1 {
        for y in -1_i32..=1 {
            for z in -1_i32..=1 {
                if x == 0 && y == 0 && z == 0 {
                    continue;
                }
                let nonzero = (x != 0) as u8 + (y != 0) as u8 + (z != 0) as u8;
                if adjacency == 6 && nonzero != 1 {
                    continue;
                }
                if adjacency == 18 && nonzero > 2 {
                    continue;
                }
                offsets.push([x, y, z]);
            }
        }
    }
    offsets
}

fn add_pos(pos: [i32; 3], offset: [i32; 3]) -> Option<[i32; 3]> {
    Some([
        pos[0].checked_add(offset[0])?,
        pos[1].checked_add(offset[1])?,
        pos[2].checked_add(offset[2])?,
    ])
}

fn within_range(eye: [f64; 3], pos: [i32; 3], range: f64) -> bool {
    let center = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    let dx = eye[0] - center[0];
    let dy = eye[1] - center[1];
    let dz = eye[2] - center[2];
    dx * dx + dy * dy + dz * dz <= range * range
}

fn group_block_values(blocks: &[String], tags: &[String]) -> Vec<String> {
    blocks.iter().cloned().chain(tags.iter().map(|tag| format!("#{tag}"))).collect()
}

fn tool_allowed(host: &dyn Host, item: ItemKey, raw_tools: &[String]) -> bool {
    raw_tools.is_empty() || CompiledItemSelectors::new(host, raw_tools).matches(host, item)
}

fn discover_connected(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    origin_state: BlockState,
    selectors: &CompiledBlockSelectors,
    adjacency: u8,
    max_blocks: usize,
    eye: [f64; 3],
    max_range: f64,
    denied: &CompiledBlockSelectors,
) -> Vec<Target> {
    let mut found = vec![Target { pos: origin, state: origin_state, is_leaf: false }];
    let mut seen = HashSet::from([origin]);
    let mut queue = VecDeque::from([origin]);
    let offsets = adjacency_offsets(adjacency);

    while let Some(pos) = queue.pop_front() {
        if found.len() >= max_blocks {
            break;
        }
        for offset in &offsets {
            if found.len() >= max_blocks {
                break;
            }
            let Some(next) = add_pos(pos, *offset) else {
                continue;
            };
            if !seen.insert(next) || !within_range(eye, next, max_range) {
                continue;
            }
            let Some(state) = level.block_state(host, next) else {
                continue;
            };
            if denied.matches(host, state) || !selectors.matches(host, state) {
                continue;
            }
            found.push(Target { pos: next, state, is_leaf: false });
            queue.push_back(next);
        }
    }

    found
}

fn find_vein_targets(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    origin_state: BlockState,
    eye: [f64; 3],
    held_item: ItemKey,
    settings: &Settings,
    denied: &CompiledBlockSelectors,
) -> Option<Vec<Target>> {
    for group in &settings.vein_groups {
        let blocks = CompiledBlockSelectors::new(host, group_block_values(&group.blocks, &group.tags));
        if !blocks.matches(host, origin_state) {
            continue;
        }
        if !tool_allowed(host, held_item, &group.tools) {
            return None;
        }
        let max_blocks = group.max_blocks.unwrap_or(settings.max_ore_blocks).clamp(1, settings.max_ore_blocks);
        let targets = discover_connected(
            host, level, origin, origin_state, &blocks,
            group.adjacency.unwrap_or(settings.adjacency),
            max_blocks, eye, settings.max_extra_range, denied,
        );
        return (targets.len() > 1).then_some(targets);
    }
    None
}

fn find_tree_targets(
    host: &mut dyn ServerHost,
    level: LevelRef,
    origin: [i32; 3],
    origin_state: BlockState,
    eye: [f64; 3],
    held_item: ItemKey,
    settings: &Settings,
    denied: &CompiledBlockSelectors,
) -> Option<Vec<Target>> {
    for group in &settings.tree_groups {
        let logs = CompiledBlockSelectors::new(host, group.logs.clone());
        if !logs.matches(host, origin_state) {
            continue;
        }
        if !tool_allowed(host, held_item, &group.tools) {
            return None;
        }

        let max_logs = group.max_logs.unwrap_or(settings.max_tree_logs).clamp(1, settings.max_tree_logs);
        let mut targets = discover_connected(
            host, level, origin, origin_state, &logs,
            group.adjacency.unwrap_or(settings.adjacency),
            max_logs, eye, settings.max_tree_range, denied,
        );
        if targets.len() < 2 {
            continue;
        }

        if settings.break_leaves && settings.max_leaf_blocks > 0 && !group.leaves.is_empty() {
            let leaves = CompiledBlockSelectors::new(host, group.leaves.clone());
            collect_leaves(
                host, level, &mut targets, &leaves, denied, eye,
                settings.max_tree_range, settings.leaf_radius, settings.max_leaf_blocks,
            );
        }
        return Some(targets);
    }
    None
}

fn collect_leaves(
    host: &mut dyn ServerHost,
    level: LevelRef,
    targets: &mut Vec<Target>,
    leaves: &CompiledBlockSelectors,
    denied: &CompiledBlockSelectors,
    eye: [f64; 3],
    max_range: f64,
    radius: usize,
    max_leaves: usize,
) {
    if radius == 0 || max_leaves == 0 {
        return;
    }

    let offsets = adjacency_offsets(26);
    let mut seen: HashSet<[i32; 3]> = targets.iter().map(|target| target.pos).collect();
    let log_positions: Vec<[i32; 3]> = targets
        .iter()
        .filter(|target| !target.is_leaf)
        .map(|target| target.pos)
        .collect();
    let mut queue = VecDeque::new();
    let mut leaf_count = 0_usize;

    for log_pos in log_positions {
        for offset in &offsets {
            let Some(next) = add_pos(log_pos, *offset) else {
                continue;
            };
            if !seen.insert(next) || !within_range(eye, next, max_range) {
                continue;
            }
            let Some(state) = level.block_state(host, next) else {
                continue;
            };
            if !denied.matches(host, state) && leaves.matches(host, state) {
                targets.push(Target { pos: next, state, is_leaf: true });
                queue.push_back((next, 1_usize));
                leaf_count += 1;
                if leaf_count >= max_leaves {
                    return;
                }
            }
        }
    }

    while let Some((pos, depth)) = queue.pop_front() {
        if depth >= radius || leaf_count >= max_leaves {
            continue;
        }
        for offset in &offsets {
            if leaf_count >= max_leaves {
                return;
            }
            let Some(next) = add_pos(pos, *offset) else {
                continue;
            };
            if !seen.insert(next) || !within_range(eye, next, max_range) {
                continue;
            }
            let Some(state) = level.block_state(host, next) else {
                continue;
            };
            if denied.matches(host, state) || !leaves.matches(host, state) {
                continue;
            }
            targets.push(Target { pos: next, state, is_leaf: true });
            queue.push_back((next, depth + 1));
            leaf_count += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_default_config_is_valid() {
        let settings: Settings = toml::from_str(DEFAULT_CONFIG).expect("default TOML config must parse");
        assert!(settings.enabled);
        assert!(settings.enable_vein_mining);
        assert!(settings.enable_tree_felling);
        assert!(settings.vein_groups.iter().any(|group| group.name == "diamond"));
        assert!(settings.tree_groups.iter().any(|group| group.name == "oak"));
    }

    #[test]
    fn adjacency_modes_have_expected_neighbour_counts() {
        assert_eq!(adjacency_offsets(6).len(), 6);
        assert_eq!(adjacency_offsets(18).len(), 18);
        assert_eq!(adjacency_offsets(26).len(), 26);
    }

    #[test]
    fn invalid_adjacency_falls_back_to_26() {
        assert_eq!(valid_adjacency(9), 26);
        assert_eq!(adjacency_offsets(9).len(), 26);
    }

    #[test]
    fn reach_check_uses_block_centres() {
        assert!(within_range([0.5, 64.5, 0.5], [0, 64, 0], 0.1));
        assert!(!within_range([0.5, 64.5, 0.5], [5, 64, 0], 4.0));
    }
}
