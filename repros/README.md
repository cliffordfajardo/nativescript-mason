# Isolated MasonKit Bug Reproductions (`repros/ios-masonkit-bugs`)

Minimal, framework-agnostic reproductions isolated directly to `mason-core`, `packages/nativescript-masonkit`, and `mason-ios` (no third-party UI libraries).

| Issue | Area | Reproduction File | Related `ns-effect-ui` / `effect` Issue(s) |
|---|---|---|---|
| [`#228`](https://github.com/triniwiz/nativescript-mason/issues/228) | `mason-core`: `overflow-y: auto\|scroll` + `flex-grow: 1` + `height: auto` collapses to content height (verified NOT a Taffy bug) | [`crates/mason-core/tests/repro_scroll_container_flex_grow.rs`](../crates/mason-core/tests/repro_scroll_container_flex_grow.rs) | `nstudio/ns-effect-ui#3` (Repro 09) |
| [`#229`](https://github.com/triniwiz/nativescript-mason/issues/229) | `mason-ios`: `MasonPasswordInput` never emits `"input"` (`textViewDidChange` on a `UITextField`) + `.Email` missing `autocapitalizationType = .none` | [`packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift`](../packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift) | `nstudio/ns-effect-ui#8`, `#3` (Repro 05) |
| [`#230`](https://github.com/triniwiz/nativescript-mason/issues/230) | `mason-ios`: `position: sticky` direct child of scroll container walks past `host` up to `UIWindow` and displaces element at scroll offset `0` | [`packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift`](../packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift) | `nstudio/ns-effect-ui#3` (Repro 10) |
| [`#231`](https://github.com/triniwiz/nativescript-mason/issues/231) | `mason-ios`: `MasonElementHelpers.hitTest` rejects `0x0` `overflow: visible` containers before recursing into overflowing children | [`packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift`](../packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift) | `nstudio/ns-effect-ui#5`, `#3` (Repro 02), `Effect-TS/effect#11060` |
| [`#232`](https://github.com/triniwiz/nativescript-mason/issues/232) | `nativescript-masonkit`: dynamic/small/large viewport units (`dvh`/`svh`/`lvh`/`dvw`/`svw`/`lvw`) missing from `unitToCssPx`, `GRID_RELATIVE_LENGTH`, `SIDE_TOKEN`, `UNITS_CORE_MISREADS`, `VIEWPORT_UNIT_TEXT` | [`packages/nativescript-masonkit/repro-dynamic-viewport-units.spec.ts`](../packages/nativescript-masonkit/repro-dynamic-viewport-units.spec.ts) | `nstudio/ns-effect-ui#3` (Repro 10) |
| [`#233`](https://github.com/triniwiz/nativescript-mason/issues/233) | `nativescript-masonkit`: root entry points (`index.*.ts`) export `MasonList` as `Ul`/`Ol`, shadowing `web.ts`'s `BlockElement` `Ul`/`Ol` (and `list/index.ios.ts` `_addViewToNativeVisualTree` is a no-op) | [`packages/nativescript-masonkit/repro-root-ul-ol-shadowing.spec.ts`](../packages/nativescript-masonkit/repro-root-ul-ol-shadowing.spec.ts) | `nstudio/ns-effect-ui#10`, `#3` (Repro 07) |
| [`#234`](https://github.com/triniwiz/nativescript-mason/issues/234) | `mason-ios`: `Button` (`MasonButton`) and non-`<summary>` `MasonUIView` lack `UIAccessibility` defaults | [`packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift`](../packages/nativescript-masonkit/src-native/mason-ios/Mason/MasonTests/ReproIosBugsTests.swift) | `nstudio/ns-effect-ui#3` (Repro 11) |

## Running

### Rust (`mason-core`)
```bash
cargo test -p mason-core --test repro_scroll_container_flex_grow
```

### TypeScript (`nativescript-masonkit` Vitest)
```bash
npx vitest run --config tools/testing/vitest.config.ts \
  packages/nativescript-masonkit/repro-dynamic-viewport-units.spec.ts \
  packages/nativescript-masonkit/repro-root-ul-ol-shadowing.spec.ts
```

### iOS (`MasonTests`)
Run `ReproIosBugsTests` in the `Mason` Xcode test scheme (`packages/nativescript-masonkit/src-native/mason-ios/Mason/Mason.xcodeproj`).
