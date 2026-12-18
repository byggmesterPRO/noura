# Lucide icons

Noura's desktop app uses Lucide icons, matching the marketing site and documentation.

## Source

- Package: `@lucide/svelte` 1.94.0 from npm, pinned in `bun.lock`
- Integrity: `sha512-mS8AiC38M0lZ25gve4k4Fyw9K5ATWZlcbTOSRoaXsxqXTcVH0Xkxek7Pdk84Kac3sl7FXQn1wK/ItvCFD4ufyg==`
- Source path: `dist/icons/<name>.svelte`, the `__iconData.node` SVG element definitions
- Upstream project: https://github.com/lucide-icons/lucide
- License: ISC, Copyright (c) 2026 Lucide Icons and Contributors; derived Feather icons under MIT, Copyright (c) 2013-present Cole Bemis, from the package's `LICENSE`

## Destination

`crates/app-ui/src/icons/lucide.rs` stores these 47 icons as SVG element lists on a 24-unit grid: `files`, `square-check`, `calendar`, `circle`, `folder-kanban`, `search`, `settings`, `folder`, `folder-open`, `file-text`, `file-type`, `file-image`, `chevron-right`, `chevron-down`, `chevron-left`, `square-pen`, `folder-plus`, `chevrons-down-up`, `circle-check`, `plus`, `x`, `a-large-small`, `keyboard`, `circle-user`, `puzzle`, `plug`, `refresh-cw`, `info`, `sun`, `moon`, `monitor`, `arrow-up-right`, `copy`, `check`, `triangle-exclamation-point`, `file`, `send`, `ellipsis`, `trash`, `square`, `loader-circle`, `arrow-left`, `circle-x`, `key-round`, `download`, `languages`, and `radio`.

## Modifications

A script extracted each icon's `__iconData.node` array into a Rust constant of SVG element strings. On `key-round`, `fill="currentColor"` was changed to `fill="white"` so `resvg` renders the dot white before tinting. `crates/app-ui/src/icons/mod.rs` wraps each icon in a `24×24` SVG and renders it with `resvg`: inactive icons use `stroke-width="1.85"` with no fill, active non-orb icons use `stroke-width="2.25"` with `fill="white" fill-opacity="0.16"` on closed elements, and the active orb (`circle`) renders solid white.

## Notices

`THIRD_PARTY_NOTICES.md` and `apps/desktop/packaging/about.hbs` carry the full ISC license and the Feather MIT license from `@lucide/svelte`'s `LICENSE`.

## Review

Reviewed for the repository owner on 2026-12-18.
