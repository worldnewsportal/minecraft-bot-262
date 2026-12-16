# VeinWood

VeinWood is one native Rust mod for the Sunrise-based Minecraft Rust Edition runtime (Starling Preview). It combines configurable Vein Miner and Tree Felling in one package.

## Features

- Vein mining for configured block groups with 6, 18 or 26-neighbour connectivity.
- Separate block limits for ore veins, tree logs and leaves.
- Per-group tool allow-lists using exact item IDs or item tags.
- Block selectors accept exact namespaced IDs or tags, including modded blocks and tags.
- Tree groups keep species separate and support logs, wood, stripped wood, custom leaf blocks and custom Nether-style trees.
- Optional leaf clearing with a configurable search radius.
- Sneak-to-activate mode.
- Optional routing of extra-block drops into the player's inventory.
- Durability reserve: batches are shortened conservatively to preserve the requested margin.
- Config hot reload while the world is running.
- Break-hook preflight for the initiating and extra blocks, plus an extra-block eye-distance limit.
- The original clicked block is left to the normal game break path.

## Target and compatibility

- Minecraft data version: 26.3.
- Sunrise build pin: 814d486a73389a36d02a4e5b1e04e43edd13a439 (dev-2026-12-02-814d486).
- Intended runtime: Starling Preview built on Sunrise, ARM64 and desktop Sunrise builds using the same pinned API.
- The output is a native .smod source package, not a Fabric/Forge .jar and not an old Horizon .hnmod.

Do not assume compatibility with Starling Stable 0.9.x: that release line uses the older Horizon mod API. Use a Starling Preview release built on Sunrise whose game build matches this pin.

## Install on Starling Preview

1. Install a matching Sunrise-based Starling Preview APK.
2. Copy veinwood.smod to the device and open it with Starling, or place it in the instance's sunrise-native-mods directory.
3. Enable VeinWood under Options > Mods.
4. Open its native-mod entry and choose Compile. The Preview build service compiles the native library for that exact APK.
5. Restart into the compiled build, open a world and hold Sneak while breaking a configured ore or log.

After updating Starling Preview, compile the native mods again. Native libraries are tied to the exact installed APK.

## Configuration

The server config is created at:

    config/veinwood/veinwood.toml

On an integrated world, Sunrise may resolve the server config under the world's serverconfig override first. Edits are picked up by managed config reload.

### Add any block you want

Create a group for the exact block ID:

~~~toml
[[vein_groups]]
name = "my_mod_crystal"
blocks = ["examplemod:blue_crystal_ore", "examplemod:deepslate_blue_crystal_ore"]
tags = []
tools = ["#minecraft:pickaxes"]
adjacency = 26
max_blocks = 80
~~~

Or use a modded tag:

~~~toml
[[vein_groups]]
name = "all_modded_ores"
blocks = []
tags = ["c:ores"]
tools = ["#minecraft:pickaxes"]
adjacency = 18
max_blocks = 64
~~~

For a custom tree:

~~~toml
[[tree_groups]]
name = "my_mod_tree"
logs = ["examplemod:bluewood_log", "examplemod:bluewood_wood", "examplemod:stripped_bluewood_log"]
leaves = ["examplemod:bluewood_leaves"]
tools = ["#minecraft:axes"]
adjacency = 26
max_logs = 160
~~~

Selector rules:

- namespace:block means one exact block.
- #namespace:tag means every block in that live merged tag.
- tools use the same syntax for item IDs and item tags.
- Blocks in the same group are treated as one connected family. Put different ore families or tree species into different groups.
- deny_blocks and deny_tags exclude blocks even when a group otherwise matches.

### Main options

| Key | Default | Description |
|---|---:|---|
| enabled | true | Global switch |
| enable_vein_mining | true | Enable Vein Miner |
| enable_tree_felling | true | Enable Treecapitator |
| require_sneak | true | Hold Sneak for activation |
| require_correct_tool_for_drops | true | Check harvest/tool rules for ore and log blocks |
| break_leaves | true | Include configured leaf blocks |
| drops_to_inventory | false | Put extra-block drops into inventory |
| max_extra_range | 4.5 | Maximum eye-to-block-centre distance for extra blocks; hard-clamped to 6 |
| max_tree_range | 24.0 | Independent tree and leaf scan range; clamped to 4–32 |
| tool_durability_reserve | 2 | Keep this much tool durability unused |
| adjacency | 26 | Default connectivity; 6, 18 or 26 |
| max_ore_blocks | 64 | Global cap per vein |
| max_tree_logs | 128 | Global cap per tree |
| max_leaf_blocks | 192 | Global cap for leaves |
| leaf_radius | 4 | Leaf search depth from connected logs |

A group's adjacency and max_blocks / max_logs override the global defaults. The runtime applies safe caps to prevent malformed settings from causing unbounded scans.

## Important safety and parity notes

Sunrise's PlayerRef::destroy_block uses the normal player-break path for each extra block: it runs break hooks, normal loot/drop calculation, item wear, mined statistics and exhaustion. VeinWood asks PlayerRef::break_canceled for the initiating and extra positions, so protection mods implemented as break hooks can veto those extra breaks.

The direct player-break API is not a dig packet: Sunrise documents that it does not itself perform vanilla spawn-protection, reach or mining-progress checks. VeinWood adds an eye-distance bound for extra blocks and checks destroy_progress, but it cannot claim exact vanilla spawn-protection parity for extra blocks. Keep the range conservative and test on the server/modpack you use. Server owners should test any spawn-protection or claim-protection plugin before enabling the mod for players.

Leaves are optional because some servers prefer natural leaf decay. When break_leaves is true, VeinWood removes configured leaves through ordinary player block-breaks; leaf drops follow the game's normal tool and loot rules.

## Build

The GitHub Actions workflow:
1. Installs the Sunrise mod tool at the pinned Sunrise revision.
2. Generates the official native mod scaffold.
3. Copies VeinWood's Rust source into that scaffold.
4. Runs cargo sunrise-mod check, cargo test and cargo sunrise-mod build.
5. Uploads veinwood.smod as a workflow artifact.

The build checks compile-time API compatibility and unit tests. It does not replace a live in-game test on the target Starling Preview APK.

## License

This is an independent implementation. It does not copy code or assets from Vein Miner, TreeCapitator, or other third-party mods. Check each referenced project's license before redistributing their code or assets.
