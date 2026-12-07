# gpui-mobile-components

`fiber` is a design system of intents for gpui-kit applications that run on a desktop and on a phone: aiddiction, matterfast and money-manager. You write a screen once; each intent draws itself in two **Material 3** skins, which differ only in density and in what a pointer can do: the **pointer** skin is Material at desktop density with pointer affordances (hover, a focus ring, tooltips, context menus, sortable tables, a title bar and a status bar), the **touch** skin is Material at phone density (48 dp targets, a pressed state layer, a navigation bar, a FAB, bottom sheets, gestures). It is built on `gpui-adaptive-colors` and `gpui-android-glue`.

| Desktop | Phone |
|---|---|
| ![](docs/images/desktop-person.png) | ![](docs/images/phone-lists.png) |

- `crates/fiber`: the design system (32 intents and foundations).
- `crates/gallery`: every intent in one window, in either skin.
- `docs/`: [the documentation](docs/README.md), one page per component, plus [testing](docs/testing.md).
- `design/`: the proposal's previews, as uploaded to Claude Design.

```sh
build-aux/cargo.sh test --offline -p fiber
build-aux/cargo.sh run -p gallery
GALLERY_INPUT=touch GALLERY_SIZE=400x800 build-aux/cargo.sh run -p gallery
```
