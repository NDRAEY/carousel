# 🎠 Сarusel Roadmap
Sorted by dependencies: structure and public API first, then quick wins, then features, then heavy and stabilizing work.
Numbers in parentheses refer to the original Todo item.

> 🔀 Tasks can generally be picked in any order. The phase order is just a suggested path that minimizes rework; where a task really depends on another one, it is mentioned in the notes.

> 🕰️ Means `in progress`

## Legend

| Mark | Complexity | Rough size              |
|------|------------|-------------------------|
| 🔥 H | Hot        | up to a hour            |
| 🟢 S | Small      | up to a couple of hours |
| 🟡 M | Medium     | about a day             |
| 🔴 L | Large      | several days or more    |

---

## 🧹 Phase 0: Housekeeping

Cheap tasks that unblock everything else.

- [x] 🟢 S: Rename `PhysicsStepCtxt` → `PhysicsSyncCtxt` and update all usages and docs (13)
- [ ] 🟡 M: Find all broken or plain-text type references in doc comments (11)
- [ ] 🟡 M: Replace them with proper intra-doc links ``[`Type`]`` (11)
- [ ] 🟢 S: Add a CI check: `cargo doc` with `-D rustdoc::broken_intra_doc_links` (11)
- [ ] 🟢 S: Choose a logging approach (`log` facade vs. a custom one) (21)
- [ ] 🟡 M: Add log calls to init, resource loading, audio, and physics errors (21)
- [ ] 🟢 S: Wire up raylib's trace log callback to the engine logger (21)
- [ ] 🔴 L: Replace raylib's math types and separated `x`, `y` in components with `glam`'s ones

## 🏗️ Phase 1: Project structure and API foundation

- [ ] 🕰️ M: Break down large modules into smaller ones based on their functionality
- [ ] 🕰️ M: Sort the modules by functionality and improve the project's structure
- [ ] 🕰️ M: Design wrappers for raylib types: `Color`, `Vector2`, `Rectangle`, `Texture2D`, `Image`, `Font`, etc.
- [ ] 🔴 L: Implement wrappers with `From`/`Into` conversions to raw raylib types
- [ ] 🟢 S: Derive the needed traits on them (`Copy`, `Debug`, `PartialEq`, later `Serialize`)
- [ ] 🔴 L: Replace raylib types in the public API with wrappers

> Wrappers go before serialization, tweens, and shaders, since they define the types those features work with.

## 🔊 Phase 2: Audio rework

- [ ] 🟡 M: Define the responsibilities of `AudioCtxt` (main thread, playback control) vs `AudioSyncCtxt` (sync/shared) (3)
- [ ] 🔴 L: Implement the split and migrate existing audio calls (3)
- [ ] 🟡 M: Keep the `Audio` component after playback ends and add a `playing` flag/state instead of removing it (4)
- [ ] 🟡 M: Update systems that relied on the component's removal (4)
- [ ] 🟡 M: Add an `EntityId` → `PlayerId` mapping inside the audio context (2, 3, 4)
- [ ] 🟢 S: Remove mapping entries when the entity is despawned or its audio is dropped (2, 3, 4)
- [ ] 🟡 M: Sync the ECS `Audio` component → its state in the audio context (volume, pause, stop requests) (2, 3, 4)
- [ ] 🟡 M: Sync the audio context state → the ECS `Audio` component (`playing` flag, finished playback) (2, 3, 4)
- [ ] 🟢 S: Add `pause` (2)
- [ ] 🟢 S: Add `resume` (2)
- [ ] 🟢 S: Add `stop` (2)
- [ ] 🟢 S: Add `set_volume` (2)
- [ ] 🟢 S: Add tests or an example covering all four audio functions (2)

## ⚙️ Phase 3: Physics

Physics is built on `rapier2d`, so friction is a collider property rather than something resolved by hand.

- [ ] 🟢 S: Add a `friction` field to `Body` with a builder method (1)
- [ ] 🟢 S: Pass `friction` to rapier2d's `ColliderBuilder::friction` when colliders are created (1)
- [ ] 🟡 M: Support changing friction at runtime by updating the existing collider in the collider set (1)
- [ ] 🟢 S: Choose the friction combine rule (`CoefficientCombineRule`: Average, Min, Multiply, Max) and optionally expose it per body (1)
- [ ] 🟢 S: Add a physics example that shows friction on a slope (1)

## ⚡ Phase 4: Low-hanging performance wins

- [ ] 🟡 M: Add a benchmark baseline before making changes (16)
- [ ] 🟡 M: Audit all `Vec`s that never change size after creation and convert them to `Box<[T]>` (5)
- [ ] 🟡 M: Audit all `HashMap`/`HashSet` uses and classify them by key type (6, 7)
- [ ] 🟢 S: Switch well-distributed integer/ID keys to a no-hash hasher (6)
- [ ] 🟢 S: Switch the remaining maps to `FxHashMap`/`FxHashSet` (7)
- [ ] 🟢 S: Re-run benchmarks and record the results (16)

> The benchmark baseline comes first so the "lots of optimizations" item later has a measurable starting point.

## 🎥 Phase 5: Core engine features

### Basic
- [ ] 🔥 H: Add a `Flip` component that flips a shape or a sprite

### Camera
- [ ] 🟡 M: Add a `Camera` struct (position, zoom, rotation, offset) (19)
- [ ] 🟡 M: Add a camera context and a follow/target helper (19)
- [ ] 🟢 S: Add screen ↔ world coordinate conversion (19)

### Shapes
- [ ] 🟢 S: Add line and line-thickness drawing (30)
- [ ] 🟢 S: Add rectangle outline (30)
- [ ] 🟢 S: Add triangle (filled and outline) (30)
- [ ] 🟢 S: Add circle/ellipse/polygon outlines, if missing (30)

### Text
- [ ] 🟢 S: Add basic `Text` component
- [ ] 🟢 S: Add size selection
- [ ] 🟢 S: Add custom font selection
- [ ] 🟢 S: Add alignment selection

### Events
- [ ] 🟢 S: List the raylib events not yet handled (26)
- [ ] 🟡 M: Expose them: window resize, focus, file drop, gamepad connect/disconnect, etc. (26)

### Clipboard
- [ ] 🟢 S: Add `get_text` and `set_text` (18)
- [ ] 🟢 S: Expose them through a context (18)

### Sprite sheets
- [ ] 🟡 M: Add a `SpriteSheet` type (texture + grid/frame rects) (25)
- [ ] 🟢 S: Add frame lookup by index/name (25)
- [ ] 🟢 S: Add a draw-frame helper (25)

## ⏱️ Phase 6: Tasks and tweens

### Tasks
- [ ] 🟡 M: Define a `Task` type and the API for scheduling it (once, repeating, delay, cancel) (9)
- [ ] 🟡 M: Add `TasksCtxt` with `schedule_once` and `schedule_repeating` (9)
- [ ] 🟡 M: Run the task queue in the main loop with dt-based timing (9)
- [ ] 🟢 S: Add cancel handles (9)

### Tweens
- [ ] 🟡 M: Define a `Tween` type (from, to, duration, easing) (12)
- [ ] 🟢 S: Implement the easing functions (linear, quad, cubic, sine, etc.) (12)
- [ ] 🟡 M: Add `TweenCtxt` with start, stop, and completion callbacks (12)
- [ ] 🔴 L: Add support for sequences and parallel tweens (12)

> Tweens can reuse the task scheduler's timing for delays and completion callbacks.

## 🎨 Phase 7: Graphics pipeline

### Image crate
- [ ] 🟡 M: Move image logic into `carusel-image` (29)
- [ ] 🟡 M: Add basic operations: resize, crop, flip, color tint (29)

### Shaders
- [ ] 🟡 M: Add a `Shader` wrapper (load from file/string, unload) (24)
- [ ] 🟡 M: Add uniform setters (float, vec2/3/4, int, matrix, texture) (24)
- [ ] 🟡 M: Add `begin_shader`/`end_shader` mode through a context (24)

### Post-processing
- [ ] 🔴 L: Add a render-texture pipeline (23)
- [ ] 🟡 M: Add an effect trait and a chain of effects (23)
- [ ] 🔴 L: Add built-in effects: blur, bloom, vignette, CRT (23)

## 🗺️ Phase 8: Content systems

### Tilemap
- [ ] 🟡 M: Define data structures (tileset, layers, tile ids) (15)
- [ ] 🔴 L: Add rendering with camera culling (15)
- [ ] 🔴 L: Add tile collision data and a physics integration (15)
- [ ] 🔴 L: Add a loader for an external format such as Tiled JSON (15)

### Serialization
- [ ] 🟢 S: Pick the approach (`serde` plus RON/JSON/bincode) (10)
- [ ] 🟡 M: Derive `Serialize`/`Deserialize` on components and wrappers (10)
- [ ] 🔴 L: Add save/load of a scene or world snapshot (10)
- [ ] 🔴 L: Handle asset references (paths/ids, not raw handles) (10)

## 🖼️ Phase 9: UI

- [ ] 🟡 M: Create the `carusel-ui` crate and its basic layout model (14)
- [ ] 🟡 M: Add widgets: label, button, image, panel (14)
- [ ] 🟡 M: Add input handling: hover, click, focus (14)
- [ ] 🔴 L: Add layout helpers: rows, columns, anchors, padding (14)
- [ ] 🟡 M: Add theming/styling (14)
- [ ] 🔴 L: Add advanced widgets: text input (uses the clipboard), slider, checkbox (14)

## 🔌 Phase 10: Extensibility and polish

### API pass
- [ ] 🟡 M: Add helper methods to components (27)
- [ ] 🟡 M: Add missing functions to the exposed contexts (27)
- [ ] 🟡 M: Review naming and consistency across whole crates (27)

### Plugins
- [ ] 🟡 M: Define a `Plugin` trait (`build(&mut App)` or similar) (22)
- [ ] 🔴 L: Let plugins register systems, contexts, and resources (22)
- [ ] 🟡 M: Port one built-in feature (audio or tweens) to a plugin as a proof of concept (22)

### Optimizations
- [ ] 🟡 M: Profile real scenes (16)
- [ ] 🔴 L: Fix the top hotspots: allocation reduction, cache-friendly storage, batching (16)
- [ ] 🟢 S: Compare against the Phase 4 baseline (16)

## 📱 Phase 11: Platform and docs

### Android
- [ ] 🟡 M: Audit raylib's Android support and the build toolchain (cargo-ndk/cargo-apk) (28)
- [ ] 🔴 L: Build and run a hello-world on a device or emulator (28)
- [ ] 🔴 L: Handle touch input, lifecycle (pause/resume), and asset loading (28)

### Docs
- [ ] 🔴 L: Write crate-level docs and rustdoc examples for every public type (17)
- [ ] 🟡 M: Write a getting-started guide and an examples gallery (17)
- [ ] 🟡 M: Write a short architecture overview: contexts, components, plugins (17)

---

## 📝 Notes

- 📚 Docs go through every phase: comments are written together with the code. Phase 11 is for assembling the final guide.
- 📱 Android isn't going to be left until the very end. After Phase 1 we'll make an early build prototype, so there are no surprises later.
- 🔀 Tilemap and UI can swap places depending on whether games or tools matter more at the moment.
- 🔴 The biggest risks are replacing raylib types in the public API, and the audio context split. They touch the whole codebase, so we'll do them in small steps and keep the build green.

---

## 📊 Summary

| Complexity | Count |
|------------|-------|
| 🔥 H       | 1     |
| 🟢 S       | 36    |
| 🟡 M       | 46    |
| 🔴 L       | 19    |
| Total      | 102   |
