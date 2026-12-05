# Parity with Java JEI

Audited 2026-12-05 against Just Enough Items for Minecraft Java 1.21 (mezz/JustEnoughItems), for version
**0.5.8-alpha.1** (Sunrise Dev `814d486`). Its PC evidence comes from runs of **0.5.7** (`jei-0.5.7.smod`, sha256
`373cf0946161fcf878d92fd59c6e8c3bdebaebd11fbaf03b57305a106390239c`) on Dev `ba1f24e`: 0.5.8-alpha.1 needs a Sunrise
build without a built-in JEI, so a row that 0.5.8-alpha.1 adds or changes is **Untested** until a PC run on such a
build.

**Evidence rule:** a row is Same only with evidence from a game run on a Windows PC (screenshots, log lines, named
test steps). Runs on the Linux build machine don't count. Two PC runs on 2026-12-05, profile `jeitest`, Dev `ba1f24e`:
- **Run A** (manual, 14:21): survival and creative inventories, typed search.
- **Run B** (scripted, one pass, 91 s, 0 panics): index before and after a screen, every search kind, every station
  category, a multi-category item. Its steps are named below in quotes.

Sunrise skips mod mouse and key hooks for scripted (agent) input, so clicks and keys need a run with real mouse and
keyboard input. That run is scheduled. Until then those rows are **Untested**, whatever the code does.

**Parity: 22 of 52 rows Same = 42%.** (Untested 25, Missing 0, Differs 3, Engine-blocked 2.)

| # | Feature (Java JEI) | Status | Evidence / notes |
|---|---|---|---|
| 1 | Item list beside container screens, with pages | Same | Run A + B "row1 survival inventory": list and page counter beside the survival inventory |
| 2 | Item list on the creative inventory | Same | Run A: list beside the creative tabs |
| 3 | List keeps clear of a screen's side panels (exclusion areas) | Same | Run A: the list leaves the creative tabs and the inventory panel clear |
| 4 | Fluids in the list | Same | Run B "search water": the water fluid is listed with the water items |
| 5 | Plain text search | Same | Run A: typed "diamond"; Run B "search diamond" |
| 6 | `@mod` search | Same | Run B "search @minecraft sword": the swords |
| 7 | `#tag` search | Same | Run B "search #logs": logs and stripped logs |
| 8 | `$tooltip` search | Same | Run B "search $applies": the smithing templates |
| 9 | `%creative tab` search | Same | Run B "search %redstone": the Redstone tab's items |
| 10 | `&resource id` search | Same | Run B "search &diamond_sword": one item |
| 11 | `-` exclusion and `\|` OR in search | Same | Run B "search sword -diamond" (no diamond sword), "search apple\|bread" |
| 12 | `^colour` search | Engine-blocked | Needs item colours from the engine: [sunrise#7179](https://github.com/sunrise-org/sunrise/issues/7179) |
| 13 | Search history (up and down arrows in the search box) | Untested | New in 0.5.8-alpha.1 (Up and Down in the search box); no PC run yet |
| 14 | Search aliases | Untested | New in 0.5.8-alpha.1 (`register_alias`); no PC run yet |
| 15 | Ctrl+F focuses the search box | Untested | New in 0.5.8-alpha.1; no PC run yet |
| 16 | Show/hide the list key (Ctrl+O) | Untested | Rebindable in Options > Controls since 0.5.8-alpha.1; no PC run yet |
| 17 | R / U / A keys, rebindable in Controls | Untested | Needs the real-input run |
| 18 | Left-click an item for recipes, right-click for uses | Untested | Needs the real-input run (agent clicks don't reach mods) |
| 19 | Recipe window: category tabs and pages | Same | Run B "uses furnace", "show iron_ingot": tabs per category and a page counter (paging by click is in row 18's run) |
| 20 | Back through recipe history (Backspace) | Untested | Needs the real-input run |
| 21 | Catalysts (stations) beside a category | Same | Run B: station icons beside every category (crafting table, furnaces, campfires...) |
| 22 | Clicking a category's title or tab icon shows the whole category | Untested | Needs the real-input run |
| 23 | "+" moves a recipe's items into the crafting grid, missing items in red | Untested | Needs the real-input run |
| 24 | Shift + "+" moves as many sets as fit | Untested | Needs the real-input run |
| 25 | Clicking a station's arrow shows its recipes | Untested | New in 0.5.8-alpha.1; no PC run yet |
| 26 | Hover tooltips on recipe slots, recipe id with advanced tooltips | Untested | |
| 27 | Bookmark items | Untested | Needs the real-input run |
| 28 | Bookmark recipes | Untested | Needs the real-input run |
| 29 | Bookmark fluids | Untested | New in 0.5.8-alpha.1; no PC run yet |
| 30 | Bookmarks kept between sessions | Untested | 0.5.7 could lose them when they loaded before the item list (code); fixed in 0.5.8-alpha.1, no PC run yet |
| 31 | Cheat mode: take items from the list | Untested | Needs the real-input run |
| 32 | Cheat mode checks the server's permission level | Untested | 0.5.8-alpha.1 checks the permission level out of creative (the server checks `/give` too); no PC run yet |
| 33 | Edit mode: hide items from the list | Untested | Needs the real-input run |
| 34 | Options / config screen | Differs | An options panel with a subset of Java JEI's options (code). The next version adds bookmarks to the front, the search modes, the centred search bar and fluid look-up; giving onto the cursor in cheat mode needs [sunrise#8078](https://github.com/sunrise-org/sunrise/issues/8078) |
| 35 | Recipes ready as soon as a world is joined | Untested | 0.5.7: Run B "index before any screen" showed `items 0 cards 0 categories 0` until a container screen opened; fixed in 0.5.8-alpha.1, no PC run yet |
| 36 | Crafting category | Same | Run B "uses crafting_table" |
| 37 | Smelting, blasting, smoking categories | Same | Run B "uses furnace", "uses blast_furnace", "uses smoker" |
| 38 | Campfire cooking category | Same | Run B "uses campfire" |
| 39 | Stonecutting category | Same | Run B "uses stonecutter" |
| 40 | Smithing category (incl. trims) | Same | Run B "uses smithing_table" |
| 41 | Brewing category | Same | Run B "uses brewing_stand" |
| 42 | Anvil category (repairs, enchanted books) | Same | Run B "uses anvil" |
| 43 | Composting category | Same | Run B "uses composter": chances per item |
| 44 | Fuel category | Same | Run B "uses furnace": a Fuel tab beside Smelting |
| 45 | Grindstone category | Untested | New in 0.5.8-alpha.1 (disenchanting with XP, repairs); no PC run yet |
| 46 | Information pages | Untested | |
| 47 | Plugin API: categories, recipes, catalysts, transfer handlers, subtypes, extra stacks | Untested | Used by AE2, Tinkers, Iron Furnaces, Hostile Neural Networks; no PC run of a dependent cited yet |
| 48 | Plugin API: GUI handlers, global extra areas, ghost ingredients | Untested | As row 47 |
| 49 | Runtime API: hide and add ingredients while playing | Untested | New in 0.5.8-alpha.1 (`add_ingredients_at_runtime` / `remove_ingredients_at_runtime`); no PC run yet |
| 50 | Translations | Differs | 20 languages in 0.5.8-alpha.1; Java JEI has many more |
| 51 | Item list drawing cost | Engine-blocked | About 0.35 ms a frame with the list open, nearly all in the engine's GUI item draws: [sunrise#7223](https://github.com/sunrise-org/sunrise/issues/7223) |
| 52 | Smooth page changes in big modpacks | Differs | Reported stutter when changing list pages with many mods; not investigated yet |

Extras that Java JEI does not have (not counted): world generation, loot, block drop and mob drop pages; JSON
recipe categories for content mods; GuideME's W key.
