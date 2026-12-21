# VASP

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](LICENSE)

**English** | [简体中文](README.zh-CN.md)

Language support for [VASP](https://www.vasp.at/) input files — `INCAR`, `POSCAR`, `KPOINTS`, `CONTCAR` — for the [Zed](https://zed.dev) editor.

- **Syntax highlighting** via dedicated tree-sitter grammars
- **Diagnostics** as you type: unparseable lines, wrong value types, misspelled logicals, unknown tags (VASP silently ignores them!), duplicate tags, POSCAR structure errors, KPOINTS layout errors — each with a rule code (`E101`…`H321`)
- **End-of-line inlay hints** that label every line of a POSCAR/CONTCAR/KPOINTS (`╵ Lattice: a`, `╵ Atom 3/4 · O`, `╵ Subdivisions`, …)
- **Hover** documentation for 610+ INCAR tags (type, default, one-liner, VASP Wiki link)
- **Completion** for INCAR tags, logical values (`.TRUE. / .FALSE.`) and enum values (`ALGO`, `LREAL`, `PREC`, …)

The extension ships no binary itself: it downloads the matching
[`vasp-lsp`](https://github.com/ECHOUniverse/vasp-lsp) release for your platform
(macOS arm64/x86_64, Linux x86_64/aarch64, Windows x86_64) on first use, or
uses a `vasp-lsp` from your `PATH` / `lsp.vasp-lsp.binary.path` if present.

## Important: enable inlay hints

Zed renders inlay hints only when they are enabled in your `settings.json`
(they are off by default). The line labels are the heart of this extension,
so add:

```jsonc
{
  "inlay_hints": {
    "enabled": true,
    "show_other_hints": true,
    "toggle_on_modifiers_press": { "alt": true }
  },
  // optional: show diagnostics inline instead of only in the panel
  "diagnostics": { "inline": { "enabled": true } }
}
```

Without `"enabled": true` the diagnostics, hover and completion still work —
only the end-of-line labels stay hidden.

## Example

```
Mg2 O2                                       ╵ Comment
1.0                                          ╵ Scaling factor
    3.3077869415  0.0000000000  0.0000000000  ╵ Lattice: a
   -1.6538934708  2.8646275217  0.0000000000  ╵ Lattice: b
    0.0000000000  0.0000000000  4.9828815460  ╵ Lattice: c
Mg O                                         ╵ Species names
2 2                                          ╵ Atoms per species
Direct                                       ╵ Position mode
    0.333333343  0.666666687  0.002159740    ╵ Atom 1/4 · Mg
```

## Configuration

Options are forwarded to vasp-lsp via `lsp.vasp-lsp.initialization_options`:

```jsonc
{
  "lsp": {
    "vasp-lsp": {
      "binary": { "path": "/usr/local/bin/vasp-lsp" },  // optional: use a local server binary
      "initialization_options": {
        "inlayHints": {
          "poscar": true,             // hints in POSCAR/CONTCAR
          "kpoints": true,            // hints in KPOINTS
          "verbosity": "terse",       // "terse" | "verbose"
          "prefixGlyph": true         // leading "╵" separator
        },
        "diagnostics": {
          "unknownIncarTag": "warning" // "error" | "warning" | "off"
        }
      }
    }
  }
}
```

## File detection

Files are matched by name suffix: `INCAR`, `POSCAR`, `CONTCAR`, `KPOINTS`
(case-insensitive endings). Names like `POSCAR.vasp` or `POSCAR_1` do not
match automatically — pick the language manually or add a `file_types`
mapping in your settings.

## Diagnostics reference

**INCAR** — `E101` unparseable line · `E102` value type mismatch · `E103` invalid logical · `E104` real given for integer tag · `W201` unknown tag · `W202` duplicate tag · `W203` deprecated tag · `H301` `NSW > 0` with `IBRION = -1`

**POSCAR/CONTCAR** — `E201` too few lines · `E202` number expected · `E203` species/counts mismatch · `E204` coordinate lines ≠ atom total · `E205` unknown coordinate mode · `E206` zero-volume cell · `E207` invalid selective-dynamics flag · `W211` VASP4 format · `W212` negative scaling factor · `H311` fractional coordinate outside [0, 1)

**KPOINTS** — `E301` bad k-point count · `E302` bad mode line for automatic generation · `E303` bad mesh/shift line · `E304` declared vs actual k-point count mismatch · `E305` bad line-mode endpoint · `E306` malformed/misplaced content line · `W311` pathological weights · `H321` even Monkhorst–Pack grid

## Known quirks

- **Inlay hint on the very last line**: Zed does not render an inlay hint
  anchored exactly at the end of the buffer when the file has no trailing
  newline. vasp-lsp sends the hint correctly; Zed just skips it there. Keep
  a trailing newline at end of file (Zed's default
  `ensure_final_newline_on_save: true` adds one on save) — it is harmless
  to VASP, which stops reading after the expected atom count anyway.
- **Hint-severity diagnostics** (H-codes) are not listed in Zed's project
  diagnostics panel (the panel only collects errors and warnings). They
  still appear as subtle underlines in the editor and in inline diagnostics.

## Development

- Grammars live in separate repos (`tree-sitter-vasp-incar`,
  `tree-sitter-vasp-poscar`, `tree-sitter-vasp-kpoints`) and are pinned by
  `rev` in `extension.toml`.
- The language server is [`vasp-lsp`](https://github.com/ECHOUniverse/vasp-lsp)
  (Rust, tower-lsp-server), also usable from other editors.
- Local debug: `zed: install dev extension` on this directory, then watch
  `zed --foreground` logs. `cargo check --target wasm32-wasip2` type-checks
  the glue layer.

[MITNC-1.0](LICENSE) licensed.
