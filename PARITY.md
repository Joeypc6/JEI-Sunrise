# Parity with Java JEI

Audited 2026-12-05 against Just Enough Items for Minecraft Java 1.21 (mezz/JustEnoughItems), for the released
version **0.5.7** (Sunrise Dev `ba1f24e`). Where the next, unreleased version changes a row, the note says so. That
version targets Sunrise main after sunrise-org/sunrise#7998 and is not counted here.

Evidence: the code, unit tests, and Windows play tests of 0.5.7 on Sunrise. Only runs on a Windows PC count as
in-game evidence (runs on the Linux build machine do not). A PC re-run of every Same row, with logs and screenshots
cited here, is scheduled; rows with no evidence are marked Untested.

**Parity: 34 of 52 rows Same = 65%.** (Engine-blocked 2, Missing 7, Differs 7, Untested 2.)

| # | Feature (Java JEI) | Status | Notes |
|---|---|---|---|
| 1 | Item list beside container screens, with pages | Same | |
| 2 | Item list on the creative inventory, around its tabs | Same | |
| 3 | List keeps clear of a screen's side panels (GUI exclusion areas) | Same | |
| 4 | Fluids in the list | Same | |
| 5 | Plain text search | Same | |
| 6 | `@mod` search | Same | |
| 7 | `#tag` search | Same | |
| 8 | `$tooltip` search | Same | |
| 9 | `%creative tab` search | Same | |
| 10 | `&resource id` search | Same | |
| 11 | `-` exclusion and `\|` OR in search | Same | |
| 12 | `^colour` search | Engine-blocked | Needs item colours from the engine: [sunrise#7179](https://github.com/sunrise-org/sunrise/issues/7179) |
| 13 | Search history (up and down arrows in the search box) | Missing | |
| 14 | Search aliases | Missing | |
| 15 | Ctrl+F focuses the search box | Missing | |
| 16 | Show/hide the list key (Ctrl+O) | Differs | Works, but fixed to Ctrl+O; not in Options > Controls |
| 17 | R / U / A keys, rebindable in Controls | Same | |
| 18 | Left-click an item for recipes, right-click for uses | Same | |
| 19 | Recipe window: category tabs and pages | Same | |
| 20 | Back through recipe history (Backspace) | Same | |
| 21 | Catalysts (stations) beside a category | Same | |
| 22 | Clicking a category's title or tab icon shows the whole category | Same | |
| 23 | "+" moves a recipe's items into the crafting grid, missing items in red | Same | |
| 24 | Shift + "+" moves as many sets as fit | Untested | |
| 25 | Clicking a station's arrow (crafting table, 2x2 grid, furnaces, brewing stand, anvil, smithing table) shows its recipes | Missing | Added for the next version; not yet tested on a PC |
| 26 | Hover tooltips on recipe slots, recipe id with advanced tooltips | Untested | Slot tooltips work; the recipe id line is untested |
| 27 | Bookmark items | Same | |
| 28 | Bookmark recipes | Same | |
| 29 | Bookmark fluids | Missing | |
| 30 | Bookmarks kept between sessions | Differs | Can be lost when they load before the item list is ready; fixed for the next version |
| 31 | Cheat mode: take items from the list | Same | |
| 32 | Cheat mode checks the server's permission level | Differs | No permission check before giving |
| 33 | Edit mode: hide items from the list | Same | |
| 34 | Options / config screen | Differs | An options panel with a subset of Java JEI's options |
| 35 | Recipes ready as soon as a world is joined | Differs | The list can stay empty until a container screen opens; fixed for the next version |
| 36 | Crafting category | Same | |
| 37 | Smelting, blasting, smoking categories | Same | |
| 38 | Campfire cooking category | Same | |
| 39 | Stonecutting category | Same | |
| 40 | Smithing category (incl. trims) | Same | |
| 41 | Brewing category | Same | |
| 42 | Anvil category (repairs, enchanted books) | Same | |
| 43 | Composting category | Same | |
| 44 | Fuel category | Same | |
| 45 | Grindstone category | Missing | |
| 46 | Information pages | Same | |
| 47 | Plugin API: categories, recipes, catalysts, transfer handlers, subtypes, extra stacks | Same | Rust API with the same parts; used by AE2, Tinkers, Iron Furnaces, Hostile Neural Networks |
| 48 | Plugin API: GUI handlers, global extra areas, ghost ingredients (drag onto filter slots) | Same | |
| 49 | Runtime API: hide and add ingredients while playing | Missing | Hiding is by edit mode only |
| 50 | Translations | Differs | 11 languages; Java JEI has many more |
| 51 | Item list drawing cost | Engine-blocked | About 0.35 ms a frame with the list open, nearly all in the engine's GUI item draws: [sunrise#7223](https://github.com/sunrise-org/sunrise/issues/7223) |
| 52 | Smooth page changes in big modpacks | Differs | Reported stutter when changing list pages with many mods; not investigated yet |

Extras that Java JEI does not have (not counted): world generation, loot, block drop and mob drop pages; JSON
recipe categories for content mods; GuideME's W key.
