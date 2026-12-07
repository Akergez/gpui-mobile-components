# Testing

[index](README.md)

## Building on this machine

The host has no fontconfig or xkbcommon headers. `build-aux/cargo.sh` runs cargo in the `backseating-dev` distrobox (which shares `$HOME`) when the host lacks them, and plain cargo elsewhere:

```sh
build-aux/cargo.sh test --offline -p fiber
build-aux/cargo.sh build --offline -p gallery
```

## What is tested

| Layer | Where | What |
|---|---|---|
| pure | `src/*::tests` | width bounds, scale, command order, number and date parsing, sheet placement and motion |
| GPUI context | `navigator::tests` | the stack: push, back, the companion fallback, siblings replacing each other |
| UI integration | `tests/ui.rs` | real clicks in headless windows, **in both skins**: the primary command as a button and as a FAB; a message beside the inbox on a desktop and over it on a phone, with up going back; destinations replacing the stack; a choice opening a sheet and choosing; a toggle; a root page's wide detail only where there is room; the rail preferred on a desktop with its header; a screen as the window's title bar; an answer inside a row not opening the row; a question asked in a dialog closing with its answer; a grouped list keeping its sections' order; a form closed once its work is done; a choice's options replaced; a working composer's stop; a hover bar's command not opening its item; a multiline field; a suggestion over the composer picked; a fold, a swatch and a primitive's pressable answering a press; the colours by role being the scheme's in both skins; a FAB over a row taking the press alone; a chip told by its key and "All" as none; records that fill the page laying out only the rows in view; a date field with no date while what is typed is not one; a switcher on the page |

Each UI test sets the input mode the way an application's entry point does (`fiber::init`) and opens a window at a desktop size (1280×800) or a phone size (400×800). Custom pressable elements register themselves for queries with `.test_support()` (gpui-base's `TestSupportExt`); their element ids come from the domain: a command's id, a destination's key, an option's key.

The touch sheet moves by the clock, as on a phone. A test that opens one waits for `Scale::touch().sheet_open` before pressing inside it.

## Looking at it

The gallery shows every intent:

```sh
build-aux/cargo.sh run -p gallery
GALLERY_INPUT=touch GALLERY_SIZE=400x800 build-aux/cargo.sh run -p gallery
```

| Variable | Meaning |
|---|---|
| `GALLERY_INPUT` | `touch` or `pointer` |
| `GALLERY_SIZE` | `WxH`, for example `400x800` for a phone |
| `GALLERY_ROUTE` | `lists`, `person`, `input`, `records` or `feedback` |
| `GALLERY_DEMO` | `form`, `notice`, `error`, `confirm`, `actions`, `lookup`, `menu` or `calendar`: opens it after the first frames |
| `GPUI_KEYBOARD` | a height in pixels: pretends an on-screen keyboard is up |

`build-aux/shots.sh` takes the screenshots in `docs/images/` under a private headless sway (the UI image the applications use):

```sh
build-aux/cargo.sh build --offline -p gallery
podman run --rm --userns=keep-id --cap-add=SYS_NICE --security-opt label=disable \
  -v "$PWD":/src -v "$HOME/.cargo/registry":"$HOME/.cargo/registry":ro -w /src \
  localhost/aiddiction-ui build-aux/shots.sh
```

The registry is mounted because a debug build reads gpui-kit's icons from it. `SHOTS_ONLY="desktop-lists phone-lists"` takes only those, and `SHOT_WAIT` is how many seconds each window is given before it is photographed (3 by default).

## What is not covered yet

- Touch gestures in scripted scenarios: dragging the sheet's handle, the long press, swipe back. These need raw `TouchEvent`s (see the gpui-mobile skill) or a device.
- Running on an Android device. The crate builds on the same glue and gpui-mobile revision as the applications, but has not been built for `aarch64-linux-android` here.
