---
version: alpha
name: 原生玻璃工作台 · Native Glass
description: "Cross-platform native desktop glass design language covering Windows 11 Mica/Mica Alt/Acrylic, Windows 10 layered fallback, macOS Liquid Glass/Vibrancy, opt-in HyperGlass, and Light/Dark/OLED Pure Black modes gated by six-group WCAG 2.2 AA contrast checks."
colors:
  window-bg: "#F3F3F3"
  content-bg: "rgba(255,255,255,0.50)"
  tile-bg: "rgba(255,255,255,0.65)"
  card-bg: "rgba(255,255,255,0.75)"
  bar-bg: "rgba(255,255,255,0.70)"
  hover: "rgba(0,0,0,0.04)"
  pressed: "rgba(0,0,0,0.08)"
  selection: "rgba(158,62,20,0.12)"
  border: "rgba(0,0,0,0.08)"
  divider: "rgba(0,0,0,0.06)"
  control-edge: "rgba(0,0,0,0.52)"
  ink: "#1A1A1A"
  muted: "#595959"
  accent: "#9E3E14"
  accent-text: "#8C3510"
  on-accent: "#FFFFFF"
  danger: "#B91C1C"
  window-bg-dark: "#202020"
  content-bg-dark: "rgba(255,255,255,0.04)"
  tile-bg-dark: "rgba(255,255,255,0.06)"
  card-bg-dark: "rgba(255,255,255,0.07)"
  bar-bg-dark: "rgba(38,38,38,0.70)"
  hover-dark: "rgba(255,255,255,0.08)"
  pressed-dark: "rgba(255,255,255,0.05)"
  selection-dark: "rgba(242,160,114,0.18)"
  border-dark: "rgba(255,255,255,0.09)"
  divider-dark: "rgba(255,255,255,0.07)"
  control-edge-dark: "rgba(255,255,255,0.55)"
  ink-dark: "#F3F3F3"
  muted-dark: "#B4B4B4"
  accent-dark: "#F2A072"
  accent-text-dark: "#F6B089"
  on-accent-dark: "#101418"
  danger-dark: "#FF99A4"
  window-bg-oled: "#000000"
  content-bg-oled: "#0B0B0B"
  tile-bg-oled: "#121212"
  card-bg-oled: "#161616"
  bar-bg-oled: "#0A0A0A"
  hover-oled: "#1E1E1E"
  pressed-oled: "#141414"
  selection-oled: "#35261E"
  border-oled: "#262626"
  divider-oled: "#1F1F1F"
  control-edge-oled: "#8A8A8A"
  ink-oled: "#F5F5F5"
  muted-oled: "#ADADAD"
  accent-oled: "#F2A072"
  accent-text-oled: "#F6B089"
  on-accent-oled: "#101418"
  danger-oled: "#FF99A4"
typography:
  display:
    fontFamily: '"Segoe UI Variable Display", "SF Pro Display", "PingFang SC", "Microsoft YaHei UI", system-ui, sans-serif'
    fontSize: 24px
    fontWeight: 600
    lineHeight: 1.25
  title:
    fontFamily: '"Segoe UI Variable Text", "SF Pro Text", "PingFang SC", "Microsoft YaHei UI", system-ui, sans-serif'
    fontSize: 15px
    fontWeight: 600
    lineHeight: 1.4
  body:
    fontFamily: '"Segoe UI Variable Text", "SF Pro Text", "PingFang SC", "Microsoft YaHei UI", system-ui, sans-serif'
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.45
  meta:
    fontFamily: '"Segoe UI Variable Text", "SF Pro Text", "PingFang SC", "Microsoft YaHei UI", system-ui, sans-serif'
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.4
  code:
    fontFamily: '"Cascadia Mono", "SF Mono", Consolas, ui-monospace, monospace'
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.5
rounded:
  check: 4px
  control: 6px
  card: 8px
  pill: 999px
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 24px
  xxl: 32px
---
<!-- design-atlas: entry=style:native-glass; source=first-party; license=MIT -->
<!-- palette: terracotta; reason: explicit --palette terracotta -->
<!-- customized: FerroStage Presenter Window adopts style:native-glass (terracotta) with zero-unsafe OS-stratified System Backdrop (Win11 22621+ Mica/Mica Alt, macOS vibrancy, Win10/Linux/OLED/a11y/polarity-mismatch Solid Fallback), no Windows Blurred/HyperGlass, NORMAL (400)/SEMIBOLD (600) two-weight whitelist, 4px spacing scale (4/8/12/16/24/32), desktop radius ladder (8/6/4px + explicit 999px pill exceptions), and strict Audience Window isolation (ADR-012) -->

## Overview

原生玻璃工作台（`style:native-glass`）is FerroStage's Presenter Window design language built around OS-owned System Backdrops (Windows 11 `build >= 22621` Mica and Mica Alt; macOS native vibrancy), neutral translucent Surface Washes, crisp 1 px hairlines, desktop radii (`8 px` panels/cards, `6 px` buttons/inputs/controls, `4 px` micro swatches/checks, with `999 px` capsules restricted strictly to status badges, indicator dots, and the `3 px` left selection bar), and unconditional opaque Solid Fallback (`alpha == 1.0`) for High Contrast, Reduce Transparency, OLED Pure Black (`theme = "black"`), Windows `< 22621`, Linux, unsupported cross-platform enums, and Windows polarity mismatch (`ADR-012`). Unlike `style:airy-glass`, it paints no synthesized gradient field, radial SVG blobs, or outer drop shadows on translucent panels or overlays. The Audience Window never reads this contract or presenter theme tokens.

## Colourway

The `native-glass` Colourway Dial fixes 17 canonical token roles across three appearance modes (Light, Dark, OLED Pure Black) and two surface states (translucent-reference composited over `#F3F3F3` / `#202020`, and opaque-fallback at `alpha == 1.0`). It ships six curated chromatic accent presets (`fluent-blue`, `terracotta`, `emerald`, `violet`, `rose`, `graphite`) plus `hue:<0-359>` accent derivation shaded separately for light and dark/OLED grounds.

<!-- palette:begin colourway -->
Colourway: `terracotta` (陶土暖橙 · Terracotta / Terracotta) — Light translucent-reference (composited over `#F3F3F3`).

- Available presets: `fluent-blue`, `terracotta`, `emerald`, `violet`, `rose`, `graphite`, or `hue:<0-359>`.

| Role | Value |
| --- | --- |
| `window-bg` | `#F3F3F3` |
| `content-bg` | `rgba(255,255,255,0.50)` |
| `tile-bg` | `rgba(255,255,255,0.65)` |
| `card-bg` | `rgba(255,255,255,0.75)` |
| `bar-bg` | `rgba(255,255,255,0.70)` |
| `hover` | `rgba(0,0,0,0.04)` |
| `pressed` | `rgba(0,0,0,0.08)` |
| `selection` | `rgba(158,62,20,0.12)` |
| `border` | `rgba(0,0,0,0.08)` |
| `divider` | `rgba(0,0,0,0.06)` |
| `control-edge` | `rgba(0,0,0,0.52)` |
| `ink` | `#1A1A1A` |
| `muted` | `#595959` |
| `accent` | `#9E3E14` |
| `accent-text` | `#8C3510` |
| `on-accent` | `#FFFFFF` |
| `danger` | `#B91C1C` |
<!-- palette:end colourway -->

<!-- palette:begin colourway-dark -->
Dark translucent-reference of `terracotta` (陶土暖橙 · Terracotta / Terracotta) (composited over `#202020`).

| Role | Value |
| --- | --- |
| `window-bg` | `#202020` |
| `content-bg` | `rgba(255,255,255,0.04)` |
| `tile-bg` | `rgba(255,255,255,0.06)` |
| `card-bg` | `rgba(255,255,255,0.07)` |
| `bar-bg` | `rgba(38,38,38,0.70)` |
| `hover` | `rgba(255,255,255,0.08)` |
| `pressed` | `rgba(255,255,255,0.05)` |
| `selection` | `rgba(242,160,114,0.18)` |
| `border` | `rgba(255,255,255,0.09)` |
| `divider` | `rgba(255,255,255,0.07)` |
| `control-edge` | `rgba(255,255,255,0.55)` |
| `ink` | `#F3F3F3` |
| `muted` | `#B4B4B4` |
| `accent` | `#F2A072` |
| `accent-text` | `#F6B089` |
| `on-accent` | `#101418` |
| `danger` | `#FF99A4` |
<!-- palette:end colourway-dark -->

<!-- palette:begin colourway-oled -->
OLED Pure Black (`#000000`, `alpha == 1.0`) of `terracotta` (陶土暖橙 · Terracotta / Terracotta).

| Role | Value |
| --- | --- |
| `window-bg` | `#000000` |
| `content-bg` | `#0B0B0B` |
| `tile-bg` | `#121212` |
| `card-bg` | `#161616` |
| `bar-bg` | `#0A0A0A` |
| `hover` | `#1E1E1E` |
| `pressed` | `#141414` |
| `selection` | `#35261E` |
| `border` | `#262626` |
| `divider` | `#1F1F1F` |
| `control-edge` | `#8A8A8A` |
| `ink` | `#F5F5F5` |
| `muted` | `#ADADAD` |
| `accent` | `#F2A072` |
| `accent-text` | `#F6B089` |
| `on-accent` | `#101418` |
| `danger` | `#FF99A4` |
<!-- palette:end colourway-oled -->

<!-- palette:begin colourway-opaque -->
Opaque fallback groups (`alpha == 1.0`) for `terracotta` (陶土暖橙 · Terracotta / Terracotta).

| Role | Light Opaque | Dark Opaque | OLED Pure Black |
| --- | --- | --- | --- |
| `window-bg` | `#F3F3F3` | `#202020` | `#000000` |
| `content-bg` | `#F9F9F9` | `#292929` | `#0B0B0B` |
| `tile-bg` | `#FBFBFB` | `#2D2D2D` | `#121212` |
| `card-bg` | `#FCFCFC` | `#303030` | `#161616` |
| `bar-bg` | `#FBFBFB` | `#242424` | `#0A0A0A` |
| `hover` | `#E9E9E9` | `#323232` | `#1E1E1E` |
| `pressed` | `#E0E0E0` | `#2B2B2B` | `#141414` |
| `selection` | `#EEE3DE` | `#4D3E36` | `#35261E` |
| `border` | `#E0E0E0` | `#343434` | `#262626` |
| `divider` | `#E4E4E4` | `#303030` | `#1F1F1F` |
| `control-edge` | `#757575` | `#9B9B9B` | `#8A8A8A` |
| `ink` | `#1A1A1A` | `#F3F3F3` | `#F5F5F5` |
| `muted` | `#595959` | `#B4B4B4` | `#ADADAD` |
| `accent` | `#9E3E14` | `#F2A072` | `#F2A072` |
| `accent-text` | `#8C3510` | `#F6B089` | `#F6B089` |
| `on-accent` | `#FFFFFF` | `#101418` | `#101418` |
| `danger` | `#B91C1C` | `#FF99A4` | `#FF99A4` |
<!-- palette:end colourway-opaque -->

Switch colourways with `apply style:native-glass --force --palette <preset|hue:N>` or export CSS custom properties with `palette style:native-glass --palette <preset|hue:N> --format css`. Do not edit dial values by hand.

## Colors

- **Surface stack (5 roles)**: `{colors.window-bg}` (opaque reference / inactive backing), `{colors.content-bg}` (main scrollable canvas), `{colors.tile-bg}` (home Quick Access tiles and navigation entries), `{colors.card-bg}` (64 px setting cards and expanders), and `{colors.bar-bg}` (title/tab/address/command bars with a readable **Surface Wash** floor).
- **Interactive state & lines (6 roles)**: `{colors.hover}`, `{colors.pressed}`, `{colors.selection}`, decorative `{colors.border}` and `{colors.divider}` (exempt from 3:1), and gated `{colors.control-edge}` (`>= 3.0:1` for enabled inputs, checkboxes, radios, and switch tracks).
- **Text & semantic roles (6 roles)**: `{colors.ink}`, `{colors.muted}`, `{colors.accent}` (primary fill & focus ring `>= 3.0:1`), `{colors.accent-text}` (`>= 4.5:1` across every interactive surface), `{colors.on-accent}` (`>= 4.5:1` on `{colors.accent}`), and `{colors.danger}` (`>= 4.5:1` across primary surfaces).
- **OLED Pure Black (`theme = "black"`) & opaque fallback**: All 17 tokens resolve to solid `#RRGGBB` values (`alpha == 1.0`) anchored on `#000000` (OLED) or pre-composited over `#F3F3F3` / `#202020` (Light / Dark opaque).

## Typography

- Prefer host OS native variable sans stacks (`Segoe UI Variable`, `SF Pro`, system CJK fallbacks) with tabular numerals (`tnum`) enabled on counters, metrics, and slider readouts.
- On Windows stock DirectWrite, use `NORMAL` (400) and `SEMIBOLD` (600) only; avoid `500` on mixed Latin/CJK chains.

## Layout

- Pair transparent chrome bars (`40 px` / compact `32 px` title/tab strip, `48 px` / compact `40 px` address row, `44 px` / compact `38 px` command bar) with a `232 px` two-pane Settings navigation rail collapsing to an icon strip on narrow widths and a `980 px` max-width scrolling detail column.
- Full cross-stack shell, setting card wrapping, whole-row expander, live search highlight, Appearance controls, and Home Quick Setup / Quick Access specifications live in `references/desktop-shell-settings.md`.

## Elevation & Depth

- Use neutral surface washes and 1 px hairlines rather than outer drop shadows on translucent cards, menus, or tooltips.
- Full cross-platform capability stratification (Windows 11, Windows 10 layered fallback, macOS 26+, macOS 13–15, Linux, accessibility/OLED overrides) and opt-in **HyperGlass** (**Optical Lens** & **Liquid Control**) architecture live in `references/desktop-materials.md`.

## Accessibility

Every preset and derived `hue:<0-359>` colourway must pass unrounded WCAG 2.2 AA contrast gates across all six groups (`{light, dark, oled} x {translucent-reference, opaque-fallback}`), plus `alpha == 1.0` enforcement on OLED and opaque fallback groups.

<!-- palette:begin contrast -->
Light translucent-reference contrast (composited over `#F3F3F3`):

| ID | 前景 | 背景 | 比值 | 门槛 | 用途 |
| --- | --- | --- | --- | --- | --- |
| `ink-window-bg` | `#1A1A1A` | `#F3F3F3` | 15.68 | 4.5 | 正文/标题,窗口参考底 |
| `ink-content-bg` | `#1A1A1A` | `#F9F9F9` | 16.53 | 4.5 | 正文/标题,内容画布 |
| `ink-tile-bg` | `#1A1A1A` | `#FBFBFB` | 16.82 | 4.5 | 正文/标题,瓷砖/入口面 |
| `ink-card-bg` | `#1A1A1A` | `#FCFCFC` | 16.96 | 4.5 | 正文/标题,设置卡片面 |
| `ink-bar-bg` | `#1A1A1A` | `#FBFBFB` | 16.82 | 4.5 | 正文/标题,顶栏/命令栏 |
| `ink-hover` | `#1A1A1A` | `#E9E9E9` | 14.34 | 4.5 | 正文/标题,悬停态 |
| `ink-pressed` | `#1A1A1A` | `#E0E0E0` | 13.18 | 4.5 | 正文/标题,按压态 |
| `ink-selection` | `#1A1A1A` | `#EEE3DE` | 13.82 | 4.5 | 正文/标题,选中态 |
| `muted-window-bg` | `#595959` | `#F3F3F3` | 6.31 | 4.5 | 次要文字,窗口参考底 |
| `muted-content-bg` | `#595959` | `#F9F9F9` | 6.65 | 4.5 | 次要文字,内容画布 |
| `muted-tile-bg` | `#595959` | `#FBFBFB` | 6.77 | 4.5 | 次要文字,瓷砖/入口面 |
| `muted-card-bg` | `#595959` | `#FCFCFC` | 6.83 | 4.5 | 次要文字,设置卡片面 |
| `muted-bar-bg` | `#595959` | `#FBFBFB` | 6.77 | 4.5 | 次要文字,顶栏/命令栏 |
| `muted-hover` | `#595959` | `#E9E9E9` | 5.77 | 4.5 | 次要文字,悬停态 |
| `muted-pressed` | `#595959` | `#E0E0E0` | 5.31 | 4.5 | 次要文字,按压态 |
| `muted-selection` | `#595959` | `#EEE3DE` | 5.56 | 4.5 | 次要文字,选中态 |
| `accent-text-window-bg` | `#8C3510` | `#F3F3F3` | 7.19 | 4.5 | 强调链接/文字,窗口参考底 |
| `accent-text-content-bg` | `#8C3510` | `#F9F9F9` | 7.58 | 4.5 | 强调链接/文字,内容画布 |
| `accent-text-tile-bg` | `#8C3510` | `#FBFBFB` | 7.71 | 4.5 | 强调链接/文字,瓷砖/入口面 |
| `accent-text-card-bg` | `#8C3510` | `#FCFCFC` | 7.78 | 4.5 | 强调链接/文字,设置卡片面 |
| `accent-text-bar-bg` | `#8C3510` | `#FBFBFB` | 7.71 | 4.5 | 强调链接/文字,顶栏/命令栏 |
| `accent-text-hover` | `#8C3510` | `#E9E9E9` | 6.57 | 4.5 | 强调链接/文字,悬停态 |
| `accent-text-pressed` | `#8C3510` | `#E0E0E0` | 6.04 | 4.5 | 强调链接/文字,按压态 |
| `accent-text-selection` | `#8C3510` | `#EEE3DE` | 6.34 | 4.5 | 强调链接/文字,选中态 |
| `on-accent-accent` | `#FFFFFF` | `#9E3E14` | 6.66 | 4.5 | 主按钮/强调块前景字 |
| `danger-window-bg` | `#B91C1C` | `#F3F3F3` | 5.83 | 4.5 | 危险/报错文字,窗口参考底 |
| `danger-content-bg` | `#B91C1C` | `#F9F9F9` | 6.15 | 4.5 | 危险/报错文字,内容画布 |
| `danger-tile-bg` | `#B91C1C` | `#FBFBFB` | 6.25 | 4.5 | 危险/报错文字,瓷砖/入口面 |
| `danger-card-bg` | `#B91C1C` | `#FCFCFC` | 6.31 | 4.5 | 危险/报错文字,设置卡片面 |
| `danger-bar-bg` | `#B91C1C` | `#FBFBFB` | 6.25 | 4.5 | 危险/报错文字,顶栏/命令栏 |
| `control-edge-window-bg` | `#757575` | `#F3F3F3` | 4.15 | 3 | 控件边界,窗口参考底 |
| `control-edge-content-bg` | `#787878` | `#F9F9F9` | 4.19 | 3 | 控件边界,内容画布 |
| `control-edge-tile-bg` | `#787878` | `#FBFBFB` | 4.27 | 3 | 控件边界,瓷砖/入口面 |
| `control-edge-card-bg` | `#797979` | `#FCFCFC` | 4.24 | 3 | 控件边界,设置卡片面 |
| `control-edge-bar-bg` | `#787878` | `#FBFBFB` | 4.27 | 3 | 控件边界,顶栏/命令栏 |
| `control-edge-hover` | `#707070` | `#E9E9E9` | 4.08 | 3 | 控件边界,悬停态 |
| `control-edge-pressed` | `#6C6C6C` | `#E0E0E0` | 3.98 | 3 | 控件边界,按压态 |
| `accent-focus-window-bg` | `#9E3E14` | `#F3F3F3` | 6.00 | 3 | 焦点环/选中指示,窗口参考底 |
| `accent-focus-content-bg` | `#9E3E14` | `#F9F9F9` | 6.33 | 3 | 焦点环/选中指示,内容画布 |
| `accent-focus-tile-bg` | `#9E3E14` | `#FBFBFB` | 6.44 | 3 | 焦点环/选中指示,瓷砖/入口面 |
| `accent-focus-card-bg` | `#9E3E14` | `#FCFCFC` | 6.49 | 3 | 焦点环/选中指示,设置卡片面 |
| `accent-focus-bar-bg` | `#9E3E14` | `#FBFBFB` | 6.44 | 3 | 焦点环/选中指示,顶栏/命令栏 |
| `border-window-bg` | `#E0E0E0` | `#F3F3F3` | 1.19 | 只报告 | 装饰边框,只报告,窗口参考底 |
| `border-card-bg` | `#E8E8E8` | `#FCFCFC` | 1.19 | 只报告 | 装饰边框,只报告,设置卡片面 |
| `divider-window-bg` | `#E4E4E4` | `#F3F3F3` | 1.15 | 只报告 | 装饰分割线,只报告,窗口参考底 |
| `divider-card-bg` | `#EDEDED` | `#FCFCFC` | 1.14 | 只报告 | 装饰分割线,只报告,设置卡片面 |
<!-- palette:end contrast -->

<!-- palette:begin contrast-dark -->
Dark translucent-reference contrast (composited over `#202020`):

| ID | 前景 | 背景 | 比值 | 门槛 | 用途 |
| --- | --- | --- | --- | --- | --- |
| `ink-window-bg` | `#F3F3F3` | `#202020` | 14.68 | 4.5 | 正文/标题,窗口参考底 |
| `ink-content-bg` | `#F3F3F3` | `#292929` | 13.11 | 4.5 | 正文/标题,内容画布 |
| `ink-tile-bg` | `#F3F3F3` | `#2D2D2D` | 12.41 | 4.5 | 正文/标题,瓷砖/入口面 |
| `ink-card-bg` | `#F3F3F3` | `#303030` | 11.89 | 4.5 | 正文/标题,设置卡片面 |
| `ink-bar-bg` | `#F3F3F3` | `#242424` | 13.99 | 4.5 | 正文/标题,顶栏/命令栏 |
| `ink-hover` | `#F3F3F3` | `#323232` | 11.55 | 4.5 | 正文/标题,悬停态 |
| `ink-pressed` | `#F3F3F3` | `#2B2B2B` | 12.76 | 4.5 | 正文/标题,按压态 |
| `ink-selection` | `#F3F3F3` | `#4D3E36` | 9.20 | 4.5 | 正文/标题,选中态 |
| `muted-window-bg` | `#B4B4B4` | `#202020` | 7.86 | 4.5 | 次要文字,窗口参考底 |
| `muted-content-bg` | `#B4B4B4` | `#292929` | 7.02 | 4.5 | 次要文字,内容画布 |
| `muted-tile-bg` | `#B4B4B4` | `#2D2D2D` | 6.64 | 4.5 | 次要文字,瓷砖/入口面 |
| `muted-card-bg` | `#B4B4B4` | `#303030` | 6.37 | 4.5 | 次要文字,设置卡片面 |
| `muted-bar-bg` | `#B4B4B4` | `#242424` | 7.49 | 4.5 | 次要文字,顶栏/命令栏 |
| `muted-hover` | `#B4B4B4` | `#323232` | 6.18 | 4.5 | 次要文字,悬停态 |
| `muted-pressed` | `#B4B4B4` | `#2B2B2B` | 6.83 | 4.5 | 次要文字,按压态 |
| `muted-selection` | `#B4B4B4` | `#4D3E36` | 4.92 | 4.5 | 次要文字,选中态 |
| `accent-text-window-bg` | `#F6B089` | `#202020` | 8.91 | 4.5 | 强调链接/文字,窗口参考底 |
| `accent-text-content-bg` | `#F6B089` | `#292929` | 7.96 | 4.5 | 强调链接/文字,内容画布 |
| `accent-text-tile-bg` | `#F6B089` | `#2D2D2D` | 7.54 | 4.5 | 强调链接/文字,瓷砖/入口面 |
| `accent-text-card-bg` | `#F6B089` | `#303030` | 7.22 | 4.5 | 强调链接/文字,设置卡片面 |
| `accent-text-bar-bg` | `#F6B089` | `#242424` | 8.49 | 4.5 | 强调链接/文字,顶栏/命令栏 |
| `accent-text-hover` | `#F6B089` | `#323232` | 7.01 | 4.5 | 强调链接/文字,悬停态 |
| `accent-text-pressed` | `#F6B089` | `#2B2B2B` | 7.75 | 4.5 | 强调链接/文字,按压态 |
| `accent-text-selection` | `#F6B089` | `#4D3E36` | 5.58 | 4.5 | 强调链接/文字,选中态 |
| `on-accent-accent` | `#101418` | `#F2A072` | 8.85 | 4.5 | 主按钮/强调块前景字 |
| `danger-window-bg` | `#FF99A4` | `#202020` | 8.03 | 4.5 | 危险/报错文字,窗口参考底 |
| `danger-content-bg` | `#FF99A4` | `#292929` | 7.17 | 4.5 | 危险/报错文字,内容画布 |
| `danger-tile-bg` | `#FF99A4` | `#2D2D2D` | 6.78 | 4.5 | 危险/报错文字,瓷砖/入口面 |
| `danger-card-bg` | `#FF99A4` | `#303030` | 6.50 | 4.5 | 危险/报错文字,设置卡片面 |
| `danger-bar-bg` | `#FF99A4` | `#242424` | 7.65 | 4.5 | 危险/报错文字,顶栏/命令栏 |
| `control-edge-window-bg` | `#9B9B9B` | `#202020` | 5.86 | 3 | 控件边界,窗口参考底 |
| `control-edge-content-bg` | `#9F9F9F` | `#292929` | 5.50 | 3 | 控件边界,内容画布 |
| `control-edge-tile-bg` | `#A1A1A1` | `#2D2D2D` | 5.33 | 3 | 控件边界,瓷砖/入口面 |
| `control-edge-card-bg` | `#A2A2A2` | `#303030` | 5.17 | 3 | 控件边界,设置卡片面 |
| `control-edge-bar-bg` | `#9C9C9C` | `#242424` | 5.65 | 3 | 控件边界,顶栏/命令栏 |
| `control-edge-hover` | `#A3A3A3` | `#323232` | 5.08 | 3 | 控件边界,悬停态 |
| `control-edge-pressed` | `#A0A0A0` | `#2B2B2B` | 5.41 | 3 | 控件边界,按压态 |
| `accent-focus-window-bg` | `#F2A072` | `#202020` | 7.79 | 3 | 焦点环/选中指示,窗口参考底 |
| `accent-focus-content-bg` | `#F2A072` | `#292929` | 6.96 | 3 | 焦点环/选中指示,内容画布 |
| `accent-focus-tile-bg` | `#F2A072` | `#2D2D2D` | 6.59 | 3 | 焦点环/选中指示,瓷砖/入口面 |
| `accent-focus-card-bg` | `#F2A072` | `#303030` | 6.31 | 3 | 焦点环/选中指示,设置卡片面 |
| `accent-focus-bar-bg` | `#F2A072` | `#242424` | 7.43 | 3 | 焦点环/选中指示,顶栏/命令栏 |
| `border-window-bg` | `#343434` | `#202020` | 1.31 | 只报告 | 装饰边框,只报告,窗口参考底 |
| `border-card-bg` | `#434343` | `#303030` | 1.33 | 只报告 | 装饰边框,只报告,设置卡片面 |
| `divider-window-bg` | `#303030` | `#202020` | 1.23 | 只报告 | 装饰分割线,只报告,窗口参考底 |
| `divider-card-bg` | `#3E3E3E` | `#303030` | 1.23 | 只报告 | 装饰分割线,只报告,设置卡片面 |
<!-- palette:end contrast-dark -->

<!-- palette:begin contrast-oled -->
OLED Pure Black (`#000000`, `alpha == 1.0`) contrast:

| ID | 前景 | 背景 | 比值 | 门槛 | 用途 |
| --- | --- | --- | --- | --- | --- |
| `ink-window-bg` | `#F5F5F5` | `#000000` | 19.26 | 4.5 | 正文/标题,窗口参考底 |
| `ink-content-bg` | `#F5F5F5` | `#0B0B0B` | 18.05 | 4.5 | 正文/标题,内容画布 |
| `ink-tile-bg` | `#F5F5F5` | `#121212` | 17.18 | 4.5 | 正文/标题,瓷砖/入口面 |
| `ink-card-bg` | `#F5F5F5` | `#161616` | 16.60 | 4.5 | 正文/标题,设置卡片面 |
| `ink-bar-bg` | `#F5F5F5` | `#0A0A0A` | 18.16 | 4.5 | 正文/标题,顶栏/命令栏 |
| `ink-hover` | `#F5F5F5` | `#1E1E1E` | 15.29 | 4.5 | 正文/标题,悬停态 |
| `ink-pressed` | `#F5F5F5` | `#141414` | 16.90 | 4.5 | 正文/标题,按压态 |
| `ink-selection` | `#F5F5F5` | `#35261E` | 13.31 | 4.5 | 正文/标题,选中态 |
| `muted-window-bg` | `#ADADAD` | `#000000` | 9.36 | 4.5 | 次要文字,窗口参考底 |
| `muted-content-bg` | `#ADADAD` | `#0B0B0B` | 8.77 | 4.5 | 次要文字,内容画布 |
| `muted-tile-bg` | `#ADADAD` | `#121212` | 8.35 | 4.5 | 次要文字,瓷砖/入口面 |
| `muted-card-bg` | `#ADADAD` | `#161616` | 8.06 | 4.5 | 次要文字,设置卡片面 |
| `muted-bar-bg` | `#ADADAD` | `#0A0A0A` | 8.82 | 4.5 | 次要文字,顶栏/命令栏 |
| `muted-hover` | `#ADADAD` | `#1E1E1E` | 7.43 | 4.5 | 次要文字,悬停态 |
| `muted-pressed` | `#ADADAD` | `#141414` | 8.21 | 4.5 | 次要文字,按压态 |
| `muted-selection` | `#ADADAD` | `#35261E` | 6.47 | 4.5 | 次要文字,选中态 |
| `accent-text-window-bg` | `#F6B089` | `#000000` | 11.49 | 4.5 | 强调链接/文字,窗口参考底 |
| `accent-text-content-bg` | `#F6B089` | `#0B0B0B` | 10.77 | 4.5 | 强调链接/文字,内容画布 |
| `accent-text-tile-bg` | `#F6B089` | `#121212` | 10.25 | 4.5 | 强调链接/文字,瓷砖/入口面 |
| `accent-text-card-bg` | `#F6B089` | `#161616` | 9.90 | 4.5 | 强调链接/文字,设置卡片面 |
| `accent-text-bar-bg` | `#F6B089` | `#0A0A0A` | 10.83 | 4.5 | 强调链接/文字,顶栏/命令栏 |
| `accent-text-hover` | `#F6B089` | `#1E1E1E` | 9.12 | 4.5 | 强调链接/文字,悬停态 |
| `accent-text-pressed` | `#F6B089` | `#141414` | 10.08 | 4.5 | 强调链接/文字,按压态 |
| `accent-text-selection` | `#F6B089` | `#35261E` | 7.94 | 4.5 | 强调链接/文字,选中态 |
| `on-accent-accent` | `#101418` | `#F2A072` | 8.85 | 4.5 | 主按钮/强调块前景字 |
| `danger-window-bg` | `#FF99A4` | `#000000` | 10.34 | 4.5 | 危险/报错文字,窗口参考底 |
| `danger-content-bg` | `#FF99A4` | `#0B0B0B` | 9.70 | 4.5 | 危险/报错文字,内容画布 |
| `danger-tile-bg` | `#FF99A4` | `#121212` | 9.23 | 4.5 | 危险/报错文字,瓷砖/入口面 |
| `danger-card-bg` | `#FF99A4` | `#161616` | 8.91 | 4.5 | 危险/报错文字,设置卡片面 |
| `danger-bar-bg` | `#FF99A4` | `#0A0A0A` | 9.75 | 4.5 | 危险/报错文字,顶栏/命令栏 |
| `control-edge-window-bg` | `#8A8A8A` | `#000000` | 6.08 | 3 | 控件边界,窗口参考底 |
| `control-edge-content-bg` | `#8A8A8A` | `#0B0B0B` | 5.70 | 3 | 控件边界,内容画布 |
| `control-edge-tile-bg` | `#8A8A8A` | `#121212` | 5.43 | 3 | 控件边界,瓷砖/入口面 |
| `control-edge-card-bg` | `#8A8A8A` | `#161616` | 5.24 | 3 | 控件边界,设置卡片面 |
| `control-edge-bar-bg` | `#8A8A8A` | `#0A0A0A` | 5.73 | 3 | 控件边界,顶栏/命令栏 |
| `control-edge-hover` | `#8A8A8A` | `#1E1E1E` | 4.83 | 3 | 控件边界,悬停态 |
| `control-edge-pressed` | `#8A8A8A` | `#141414` | 5.34 | 3 | 控件边界,按压态 |
| `accent-focus-window-bg` | `#F2A072` | `#000000` | 10.05 | 3 | 焦点环/选中指示,窗口参考底 |
| `accent-focus-content-bg` | `#F2A072` | `#0B0B0B` | 9.42 | 3 | 焦点环/选中指示,内容画布 |
| `accent-focus-tile-bg` | `#F2A072` | `#121212` | 8.96 | 3 | 焦点环/选中指示,瓷砖/入口面 |
| `accent-focus-card-bg` | `#F2A072` | `#161616` | 8.66 | 3 | 焦点环/选中指示,设置卡片面 |
| `accent-focus-bar-bg` | `#F2A072` | `#0A0A0A` | 9.47 | 3 | 焦点环/选中指示,顶栏/命令栏 |
| `border-window-bg` | `#262626` | `#000000` | 1.39 | 只报告 | 装饰边框,只报告,窗口参考底 |
| `border-card-bg` | `#262626` | `#161616` | 1.20 | 只报告 | 装饰边框,只报告,设置卡片面 |
| `divider-window-bg` | `#1F1F1F` | `#000000` | 1.27 | 只报告 | 装饰分割线,只报告,窗口参考底 |
| `divider-card-bg` | `#1F1F1F` | `#161616` | 1.10 | 只报告 | 装饰分割线,只报告,设置卡片面 |
<!-- palette:end contrast-oled -->

<!-- palette:begin contrast-opaque -->
Opaque fallback — Light (`alpha == 1.0`):

| ID | 前景 | 背景 | 比值 | 门槛 | 用途 |
| --- | --- | --- | --- | --- | --- |
| `ink-window-bg` | `#1A1A1A` | `#F3F3F3` | 15.68 | 4.5 | 正文/标题,窗口参考底 |
| `ink-content-bg` | `#1A1A1A` | `#F9F9F9` | 16.53 | 4.5 | 正文/标题,内容画布 |
| `ink-tile-bg` | `#1A1A1A` | `#FBFBFB` | 16.82 | 4.5 | 正文/标题,瓷砖/入口面 |
| `ink-card-bg` | `#1A1A1A` | `#FCFCFC` | 16.96 | 4.5 | 正文/标题,设置卡片面 |
| `ink-bar-bg` | `#1A1A1A` | `#FBFBFB` | 16.82 | 4.5 | 正文/标题,顶栏/命令栏 |
| `ink-hover` | `#1A1A1A` | `#E9E9E9` | 14.34 | 4.5 | 正文/标题,悬停态 |
| `ink-pressed` | `#1A1A1A` | `#E0E0E0` | 13.18 | 4.5 | 正文/标题,按压态 |
| `ink-selection` | `#1A1A1A` | `#EEE3DE` | 13.82 | 4.5 | 正文/标题,选中态 |
| `muted-window-bg` | `#595959` | `#F3F3F3` | 6.31 | 4.5 | 次要文字,窗口参考底 |
| `muted-content-bg` | `#595959` | `#F9F9F9` | 6.65 | 4.5 | 次要文字,内容画布 |
| `muted-tile-bg` | `#595959` | `#FBFBFB` | 6.77 | 4.5 | 次要文字,瓷砖/入口面 |
| `muted-card-bg` | `#595959` | `#FCFCFC` | 6.83 | 4.5 | 次要文字,设置卡片面 |
| `muted-bar-bg` | `#595959` | `#FBFBFB` | 6.77 | 4.5 | 次要文字,顶栏/命令栏 |
| `muted-hover` | `#595959` | `#E9E9E9` | 5.77 | 4.5 | 次要文字,悬停态 |
| `muted-pressed` | `#595959` | `#E0E0E0` | 5.31 | 4.5 | 次要文字,按压态 |
| `muted-selection` | `#595959` | `#EEE3DE` | 5.56 | 4.5 | 次要文字,选中态 |
| `accent-text-window-bg` | `#8C3510` | `#F3F3F3` | 7.19 | 4.5 | 强调链接/文字,窗口参考底 |
| `accent-text-content-bg` | `#8C3510` | `#F9F9F9` | 7.58 | 4.5 | 强调链接/文字,内容画布 |
| `accent-text-tile-bg` | `#8C3510` | `#FBFBFB` | 7.71 | 4.5 | 强调链接/文字,瓷砖/入口面 |
| `accent-text-card-bg` | `#8C3510` | `#FCFCFC` | 7.78 | 4.5 | 强调链接/文字,设置卡片面 |
| `accent-text-bar-bg` | `#8C3510` | `#FBFBFB` | 7.71 | 4.5 | 强调链接/文字,顶栏/命令栏 |
| `accent-text-hover` | `#8C3510` | `#E9E9E9` | 6.57 | 4.5 | 强调链接/文字,悬停态 |
| `accent-text-pressed` | `#8C3510` | `#E0E0E0` | 6.04 | 4.5 | 强调链接/文字,按压态 |
| `accent-text-selection` | `#8C3510` | `#EEE3DE` | 6.34 | 4.5 | 强调链接/文字,选中态 |
| `on-accent-accent` | `#FFFFFF` | `#9E3E14` | 6.66 | 4.5 | 主按钮/强调块前景字 |
| `danger-window-bg` | `#B91C1C` | `#F3F3F3` | 5.83 | 4.5 | 危险/报错文字,窗口参考底 |
| `danger-content-bg` | `#B91C1C` | `#F9F9F9` | 6.15 | 4.5 | 危险/报错文字,内容画布 |
| `danger-tile-bg` | `#B91C1C` | `#FBFBFB` | 6.25 | 4.5 | 危险/报错文字,瓷砖/入口面 |
| `danger-card-bg` | `#B91C1C` | `#FCFCFC` | 6.31 | 4.5 | 危险/报错文字,设置卡片面 |
| `danger-bar-bg` | `#B91C1C` | `#FBFBFB` | 6.25 | 4.5 | 危险/报错文字,顶栏/命令栏 |
| `control-edge-window-bg` | `#757575` | `#F3F3F3` | 4.15 | 3 | 控件边界,窗口参考底 |
| `control-edge-content-bg` | `#757575` | `#F9F9F9` | 4.38 | 3 | 控件边界,内容画布 |
| `control-edge-tile-bg` | `#757575` | `#FBFBFB` | 4.45 | 3 | 控件边界,瓷砖/入口面 |
| `control-edge-card-bg` | `#757575` | `#FCFCFC` | 4.49 | 3 | 控件边界,设置卡片面 |
| `control-edge-bar-bg` | `#757575` | `#FBFBFB` | 4.45 | 3 | 控件边界,顶栏/命令栏 |
| `control-edge-hover` | `#757575` | `#E9E9E9` | 3.80 | 3 | 控件边界,悬停态 |
| `control-edge-pressed` | `#757575` | `#E0E0E0` | 3.49 | 3 | 控件边界,按压态 |
| `accent-focus-window-bg` | `#9E3E14` | `#F3F3F3` | 6.00 | 3 | 焦点环/选中指示,窗口参考底 |
| `accent-focus-content-bg` | `#9E3E14` | `#F9F9F9` | 6.33 | 3 | 焦点环/选中指示,内容画布 |
| `accent-focus-tile-bg` | `#9E3E14` | `#FBFBFB` | 6.44 | 3 | 焦点环/选中指示,瓷砖/入口面 |
| `accent-focus-card-bg` | `#9E3E14` | `#FCFCFC` | 6.49 | 3 | 焦点环/选中指示,设置卡片面 |
| `accent-focus-bar-bg` | `#9E3E14` | `#FBFBFB` | 6.44 | 3 | 焦点环/选中指示,顶栏/命令栏 |
| `border-window-bg` | `#E0E0E0` | `#F3F3F3` | 1.19 | 只报告 | 装饰边框,只报告,窗口参考底 |
| `border-card-bg` | `#E0E0E0` | `#FCFCFC` | 1.29 | 只报告 | 装饰边框,只报告,设置卡片面 |
| `divider-window-bg` | `#E4E4E4` | `#F3F3F3` | 1.15 | 只报告 | 装饰分割线,只报告,窗口参考底 |
| `divider-card-bg` | `#E4E4E4` | `#FCFCFC` | 1.24 | 只报告 | 装饰分割线,只报告,设置卡片面 |

Opaque fallback — Dark (`alpha == 1.0`):

| ID | 前景 | 背景 | 比值 | 门槛 | 用途 |
| --- | --- | --- | --- | --- | --- |
| `ink-window-bg` | `#F3F3F3` | `#202020` | 14.68 | 4.5 | 正文/标题,窗口参考底 |
| `ink-content-bg` | `#F3F3F3` | `#292929` | 13.11 | 4.5 | 正文/标题,内容画布 |
| `ink-tile-bg` | `#F3F3F3` | `#2D2D2D` | 12.41 | 4.5 | 正文/标题,瓷砖/入口面 |
| `ink-card-bg` | `#F3F3F3` | `#303030` | 11.89 | 4.5 | 正文/标题,设置卡片面 |
| `ink-bar-bg` | `#F3F3F3` | `#242424` | 13.99 | 4.5 | 正文/标题,顶栏/命令栏 |
| `ink-hover` | `#F3F3F3` | `#323232` | 11.55 | 4.5 | 正文/标题,悬停态 |
| `ink-pressed` | `#F3F3F3` | `#2B2B2B` | 12.76 | 4.5 | 正文/标题,按压态 |
| `ink-selection` | `#F3F3F3` | `#4D3E36` | 9.20 | 4.5 | 正文/标题,选中态 |
| `muted-window-bg` | `#B4B4B4` | `#202020` | 7.86 | 4.5 | 次要文字,窗口参考底 |
| `muted-content-bg` | `#B4B4B4` | `#292929` | 7.02 | 4.5 | 次要文字,内容画布 |
| `muted-tile-bg` | `#B4B4B4` | `#2D2D2D` | 6.64 | 4.5 | 次要文字,瓷砖/入口面 |
| `muted-card-bg` | `#B4B4B4` | `#303030` | 6.37 | 4.5 | 次要文字,设置卡片面 |
| `muted-bar-bg` | `#B4B4B4` | `#242424` | 7.49 | 4.5 | 次要文字,顶栏/命令栏 |
| `muted-hover` | `#B4B4B4` | `#323232` | 6.18 | 4.5 | 次要文字,悬停态 |
| `muted-pressed` | `#B4B4B4` | `#2B2B2B` | 6.83 | 4.5 | 次要文字,按压态 |
| `muted-selection` | `#B4B4B4` | `#4D3E36` | 4.92 | 4.5 | 次要文字,选中态 |
| `accent-text-window-bg` | `#F6B089` | `#202020` | 8.91 | 4.5 | 强调链接/文字,窗口参考底 |
| `accent-text-content-bg` | `#F6B089` | `#292929` | 7.96 | 4.5 | 强调链接/文字,内容画布 |
| `accent-text-tile-bg` | `#F6B089` | `#2D2D2D` | 7.54 | 4.5 | 强调链接/文字,瓷砖/入口面 |
| `accent-text-card-bg` | `#F6B089` | `#303030` | 7.22 | 4.5 | 强调链接/文字,设置卡片面 |
| `accent-text-bar-bg` | `#F6B089` | `#242424` | 8.49 | 4.5 | 强调链接/文字,顶栏/命令栏 |
| `accent-text-hover` | `#F6B089` | `#323232` | 7.01 | 4.5 | 强调链接/文字,悬停态 |
| `accent-text-pressed` | `#F6B089` | `#2B2B2B` | 7.75 | 4.5 | 强调链接/文字,按压态 |
| `accent-text-selection` | `#F6B089` | `#4D3E36` | 5.58 | 4.5 | 强调链接/文字,选中态 |
| `on-accent-accent` | `#101418` | `#F2A072` | 8.85 | 4.5 | 主按钮/强调块前景字 |
| `danger-window-bg` | `#FF99A4` | `#202020` | 8.03 | 4.5 | 危险/报错文字,窗口参考底 |
| `danger-content-bg` | `#FF99A4` | `#292929` | 7.17 | 4.5 | 危险/报错文字,内容画布 |
| `danger-tile-bg` | `#FF99A4` | `#2D2D2D` | 6.78 | 4.5 | 危险/报错文字,瓷砖/入口面 |
| `danger-card-bg` | `#FF99A4` | `#303030` | 6.50 | 4.5 | 危险/报错文字,设置卡片面 |
| `danger-bar-bg` | `#FF99A4` | `#242424` | 7.65 | 4.5 | 危险/报错文字,顶栏/命令栏 |
| `control-edge-window-bg` | `#9B9B9B` | `#202020` | 5.86 | 3 | 控件边界,窗口参考底 |
| `control-edge-content-bg` | `#9B9B9B` | `#292929` | 5.23 | 3 | 控件边界,内容画布 |
| `control-edge-tile-bg` | `#9B9B9B` | `#2D2D2D` | 4.96 | 3 | 控件边界,瓷砖/入口面 |
| `control-edge-card-bg` | `#9B9B9B` | `#303030` | 4.75 | 3 | 控件边界,设置卡片面 |
| `control-edge-bar-bg` | `#9B9B9B` | `#242424` | 5.58 | 3 | 控件边界,顶栏/命令栏 |
| `control-edge-hover` | `#9B9B9B` | `#323232` | 4.61 | 3 | 控件边界,悬停态 |
| `control-edge-pressed` | `#9B9B9B` | `#2B2B2B` | 5.09 | 3 | 控件边界,按压态 |
| `accent-focus-window-bg` | `#F2A072` | `#202020` | 7.79 | 3 | 焦点环/选中指示,窗口参考底 |
| `accent-focus-content-bg` | `#F2A072` | `#292929` | 6.96 | 3 | 焦点环/选中指示,内容画布 |
| `accent-focus-tile-bg` | `#F2A072` | `#2D2D2D` | 6.59 | 3 | 焦点环/选中指示,瓷砖/入口面 |
| `accent-focus-card-bg` | `#F2A072` | `#303030` | 6.31 | 3 | 焦点环/选中指示,设置卡片面 |
| `accent-focus-bar-bg` | `#F2A072` | `#242424` | 7.43 | 3 | 焦点环/选中指示,顶栏/命令栏 |
| `border-window-bg` | `#343434` | `#202020` | 1.31 | 只报告 | 装饰边框,只报告,窗口参考底 |
| `border-card-bg` | `#343434` | `#303030` | 1.06 | 只报告 | 装饰边框,只报告,设置卡片面 |
| `divider-window-bg` | `#303030` | `#202020` | 1.23 | 只报告 | 装饰分割线,只报告,窗口参考底 |
| `divider-card-bg` | `#303030` | `#303030` | 1.00 | 只报告 | 装饰分割线,只报告,设置卡片面 |

Opaque fallback — OLED Pure Black (`alpha == 1.0`):

| ID | 前景 | 背景 | 比值 | 门槛 | 用途 |
| --- | --- | --- | --- | --- | --- |
| `ink-window-bg` | `#F5F5F5` | `#000000` | 19.26 | 4.5 | 正文/标题,窗口参考底 |
| `ink-content-bg` | `#F5F5F5` | `#0B0B0B` | 18.05 | 4.5 | 正文/标题,内容画布 |
| `ink-tile-bg` | `#F5F5F5` | `#121212` | 17.18 | 4.5 | 正文/标题,瓷砖/入口面 |
| `ink-card-bg` | `#F5F5F5` | `#161616` | 16.60 | 4.5 | 正文/标题,设置卡片面 |
| `ink-bar-bg` | `#F5F5F5` | `#0A0A0A` | 18.16 | 4.5 | 正文/标题,顶栏/命令栏 |
| `ink-hover` | `#F5F5F5` | `#1E1E1E` | 15.29 | 4.5 | 正文/标题,悬停态 |
| `ink-pressed` | `#F5F5F5` | `#141414` | 16.90 | 4.5 | 正文/标题,按压态 |
| `ink-selection` | `#F5F5F5` | `#35261E` | 13.31 | 4.5 | 正文/标题,选中态 |
| `muted-window-bg` | `#ADADAD` | `#000000` | 9.36 | 4.5 | 次要文字,窗口参考底 |
| `muted-content-bg` | `#ADADAD` | `#0B0B0B` | 8.77 | 4.5 | 次要文字,内容画布 |
| `muted-tile-bg` | `#ADADAD` | `#121212` | 8.35 | 4.5 | 次要文字,瓷砖/入口面 |
| `muted-card-bg` | `#ADADAD` | `#161616` | 8.06 | 4.5 | 次要文字,设置卡片面 |
| `muted-bar-bg` | `#ADADAD` | `#0A0A0A` | 8.82 | 4.5 | 次要文字,顶栏/命令栏 |
| `muted-hover` | `#ADADAD` | `#1E1E1E` | 7.43 | 4.5 | 次要文字,悬停态 |
| `muted-pressed` | `#ADADAD` | `#141414` | 8.21 | 4.5 | 次要文字,按压态 |
| `muted-selection` | `#ADADAD` | `#35261E` | 6.47 | 4.5 | 次要文字,选中态 |
| `accent-text-window-bg` | `#F6B089` | `#000000` | 11.49 | 4.5 | 强调链接/文字,窗口参考底 |
| `accent-text-content-bg` | `#F6B089` | `#0B0B0B` | 10.77 | 4.5 | 强调链接/文字,内容画布 |
| `accent-text-tile-bg` | `#F6B089` | `#121212` | 10.25 | 4.5 | 强调链接/文字,瓷砖/入口面 |
| `accent-text-card-bg` | `#F6B089` | `#161616` | 9.90 | 4.5 | 强调链接/文字,设置卡片面 |
| `accent-text-bar-bg` | `#F6B089` | `#0A0A0A` | 10.83 | 4.5 | 强调链接/文字,顶栏/命令栏 |
| `accent-text-hover` | `#F6B089` | `#1E1E1E` | 9.12 | 4.5 | 强调链接/文字,悬停态 |
| `accent-text-pressed` | `#F6B089` | `#141414` | 10.08 | 4.5 | 强调链接/文字,按压态 |
| `accent-text-selection` | `#F6B089` | `#35261E` | 7.94 | 4.5 | 强调链接/文字,选中态 |
| `on-accent-accent` | `#101418` | `#F2A072` | 8.85 | 4.5 | 主按钮/强调块前景字 |
| `danger-window-bg` | `#FF99A4` | `#000000` | 10.34 | 4.5 | 危险/报错文字,窗口参考底 |
| `danger-content-bg` | `#FF99A4` | `#0B0B0B` | 9.70 | 4.5 | 危险/报错文字,内容画布 |
| `danger-tile-bg` | `#FF99A4` | `#121212` | 9.23 | 4.5 | 危险/报错文字,瓷砖/入口面 |
| `danger-card-bg` | `#FF99A4` | `#161616` | 8.91 | 4.5 | 危险/报错文字,设置卡片面 |
| `danger-bar-bg` | `#FF99A4` | `#0A0A0A` | 9.75 | 4.5 | 危险/报错文字,顶栏/命令栏 |
| `control-edge-window-bg` | `#8A8A8A` | `#000000` | 6.08 | 3 | 控件边界,窗口参考底 |
| `control-edge-content-bg` | `#8A8A8A` | `#0B0B0B` | 5.70 | 3 | 控件边界,内容画布 |
| `control-edge-tile-bg` | `#8A8A8A` | `#121212` | 5.43 | 3 | 控件边界,瓷砖/入口面 |
| `control-edge-card-bg` | `#8A8A8A` | `#161616` | 5.24 | 3 | 控件边界,设置卡片面 |
| `control-edge-bar-bg` | `#8A8A8A` | `#0A0A0A` | 5.73 | 3 | 控件边界,顶栏/命令栏 |
| `control-edge-hover` | `#8A8A8A` | `#1E1E1E` | 4.83 | 3 | 控件边界,悬停态 |
| `control-edge-pressed` | `#8A8A8A` | `#141414` | 5.34 | 3 | 控件边界,按压态 |
| `accent-focus-window-bg` | `#F2A072` | `#000000` | 10.05 | 3 | 焦点环/选中指示,窗口参考底 |
| `accent-focus-content-bg` | `#F2A072` | `#0B0B0B` | 9.42 | 3 | 焦点环/选中指示,内容画布 |
| `accent-focus-tile-bg` | `#F2A072` | `#121212` | 8.96 | 3 | 焦点环/选中指示,瓷砖/入口面 |
| `accent-focus-card-bg` | `#F2A072` | `#161616` | 8.66 | 3 | 焦点环/选中指示,设置卡片面 |
| `accent-focus-bar-bg` | `#F2A072` | `#0A0A0A` | 9.47 | 3 | 焦点环/选中指示,顶栏/命令栏 |
| `border-window-bg` | `#262626` | `#000000` | 1.39 | 只报告 | 装饰边框,只报告,窗口参考底 |
| `border-card-bg` | `#262626` | `#161616` | 1.20 | 只报告 | 装饰边框,只报告,设置卡片面 |
| `divider-window-bg` | `#1F1F1F` | `#000000` | 1.27 | 只报告 | 装饰分割线,只报告,窗口参考底 |
| `divider-card-bg` | `#1F1F1F` | `#161616` | 1.10 | 只报告 | 装饰分割线,只报告,设置卡片面 |
<!-- palette:end contrast-opaque -->

## Do's and Don'ts

### Do

- Stratify material pickers honestly by host OS capability and hide unsupported options.
- Force opaque `Solid` (`alpha == 1.0`) unconditionally under High Contrast, Reduce Transparency, OLED Pure Black, Linux, and any backdrop or capture error.
- Keep `control-edge` (`>= 3.0:1`) distinct from decorative `border` and `divider` hairlines.
- Keep popups, menus, and secondary windows opaque on Windows 10 (`build < 22621`).
- Honor reduced-motion settings for **Optical Lens** glides and **Liquid Control** capsule morphs.

### Don't

- Never paint a synthesized gradient blob field or CSS `backdrop-filter` mimic inside GPUI when OS **System Backdrop** is available.
- Never show non-functional placeholder **HyperGlass** sliders on operating systems that cannot honor them.
- Never fork or patch upstream GPUI merely for visual glass polish.
- Never let pure `#000000` or `#FFFFFF` leak into component rules outside `:root` / `:root[data-theme=...]` token blocks in Web/Tauri builds.

## Responsive Behavior

- Collapse the `232 px` Settings navigation rail into a compact icon-only strip with tooltips below the narrow-pane threshold.
- Wrap setting-card trailing controls onto their own row whenever remaining label width falls below `120 px`.
- Switch toolbar/title strips into compact density metrics (`32 px` / `40 px` / `38 px`) on compact windows.

## Known Gaps

- Windows 11 native backdrop (`Mica` / `Mica Alt`), Solid Fallback, OLED Pure Black, and notes-free Previews Layout require interactive Windows 11 (`build >= 22621`) Track A / Track B desktop verification (tracked in `#29`).
- macOS (`cfg(target_os = "macos")`) GPUI compilation/vibrancy rendering and Linux desktop native rendering are not verified on a Windows-only host.
- Opt-in external DirectComposition HyperGlass, Optical Lens, Liquid Control, and Windows `WindowBackgroundAppearance::Blurred` are intentionally excluded per `ADR-012` and workspace `unsafe_code = "forbid"`.

## FerroStage Native Presenter

- **Single Token Layer (`crates/ferrostage-ui/src/theme.rs`)**: Owns all six `style:native-glass (terracotta)` palette groups (`LIGHT`, `DARK`, `OLED`, and pre-composited `alpha == 1.0` `opaque()` fallbacks), 4 px semantic spacing constants (`4 / 8 / 12 / 16 / 24 / 32`), and desktop radius constants (`4 / 6 / 8 / 999`).
- **Two-Weight Whitelist**: Presenter typography and `DESIGN.md` permit only `NORMAL` (`400`) and `SEMIBOLD` (`600`), enforced by `crates/ferrostage-ui/tests/style_guard.rs`.
- **OS-Native Material Engine (`crates/ferrostage-ui/src/presenter/material.rs`)**: Implements the 7-tier R1 priority chain (`High Contrast -> OLED Pure Black -> User Solid / Reduce Transparency -> Unsupported Host (< 22621 / None / Linux) -> Cross-Platform Unsupported Backdrop -> Windows Polarity Mismatch Fallback -> Win11 Mica/Mica Alt or macOS Vibrancy`) with zero `unsafe`, transparent root over active glass, solid `window_bg` under opaque/OLED, shadow-free L1 panels, and shadow-free opaque (`alpha == 1.0`, `1px` border) L2 overlays.
- **Audience Isolation**: The Audience Window consumes `AudienceProjectionSnapshot` only and never reads presenter theme tokens, backdrop settings, speaker notes, Chapter Directory, or Lookahead Preview.
- **Automated vs. Manual Verification Boundary**: Contract strict validation (`design_catalog.py validate --root . --strict`), `just ci`, `style_guard`, `ferrostage-ui --features test-support`, and Windows native `just check-shell` are verified in automated gates. `slop_check.mjs` does not scan pure Rust GPUI sources (mechanical web-asset gates not run — not a pass); interactive Windows 11 (`build >= 22621`, 125% DPI) Track A/B captures and human anti-slop sign-off remain tracked in `#29`.
