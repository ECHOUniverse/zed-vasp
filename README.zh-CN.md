# VASP

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](LICENSE)

[English](README.md) | **简体中文**

面向 [Zed](https://zed.dev) 编辑器的 [VASP](https://www.vasp.at/) 输入文件（`INCAR`、`POSCAR`、`KPOINTS`、`CONTCAR`）语言支持扩展。

- **语法高亮**：专用 tree-sitter grammar
- **实时诊断**：无法解析的行、值类型错误、逻辑值拼写错误、未知 tag（VASP 会静默忽略！）、tag 重复定义、POSCAR 结构错误、KPOINTS 布局错误——每条诊断带规则编号（`E101`…`H321`）
- **行尾 inlay hints**：逐行标注 POSCAR/CONTCAR/KPOINTS 每一行的语义（`╵ Lattice: a`、`╵ Atom 3/4 · O`、`╵ Subdivisions`……）
- **Hover 文档**：610+ INCAR tag 的悬停说明（类型、默认值、一句话解释、VASP Wiki 链接）
- **补全**：INCAR tag、逻辑值（`.TRUE. / .FALSE.`）与枚举值（`ALGO`、`LREAL`、`PREC`……）

扩展自身不携带二进制：首次使用时自动为你的平台（macOS arm64/x86_64、Linux x86_64/aarch64、Windows x86_64）下载对应的
[`vasp-lsp`](https://github.com/ECHOUniverse/vasp-lsp) 预编译版本；如果你的 `PATH` 中已有 `vasp-lsp`，或通过
`lsp.vasp-lsp.binary.path` 指定了本地二进制，则直接使用。

## 重要：开启 inlay hints

Zed 默认关闭 inlay hints，需在 `settings.json` 中手动开启。行尾标注是本扩展的核心功能，请务必添加：

```jsonc
{
  "inlay_hints": {
    "enabled": true,
    "show_other_hints": true,
    "toggle_on_modifiers_press": { "alt": true }
  },
  // 可选：行内显示诊断（不开则在诊断面板/滚动条查看）
  "diagnostics": { "inline": { "enabled": true } }
}
```

不开 `"enabled": true` 时，诊断、hover、补全仍可用，只有行尾标注不显示。

## 效果示例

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

## 配置

扩展选项通过 `lsp.vasp-lsp.initialization_options` 透传给 vasp-lsp：

```jsonc
{
  "lsp": {
    "vasp-lsp": {
      "binary": { "path": "/usr/local/bin/vasp-lsp" },  // 可选：使用本地服务器二进制
      "initialization_options": {
        "inlayHints": {
          "poscar": true,             // POSCAR/CONTCAR 行尾标注
          "kpoints": true,            // KPOINTS 行尾标注
          "verbosity": "terse",       // "terse"（简） | "verbose"（详）
          "prefixGlyph": true         // 行尾 "╵" 分隔符
        },
        "diagnostics": {
          "unknownIncarTag": "warning" // "error" | "warning" | "off"
        }
      }
    }
  }
}
```

## 文件识别

按文件名后缀匹配：`INCAR`、`POSCAR`、`CONTCAR`、`KPOINTS`（大小写均可）。`POSCAR.vasp`、`POSCAR_1`
这类文件名不会自动命中——请手动选择语言，或在设置的 `file_types` 中自行关联。

## 诊断规则一览

**INCAR** — `E101` 行无法解析 · `E102` 值类型不符 · `E103` 逻辑值非法 · `E104` 整型 tag 收到实数 · `W201` 未知 tag · `W202` tag 重复定义 · `W203` 弃用 tag · `H301` `NSW > 0` 但 `IBRION = -1`

**POSCAR/CONTCAR** — `E201` 行数不足 · `E202` 应为数值 · `E203` 物种数与原子数不匹配 · `E204` 坐标行数 ≠ 原子总数 · `E205` 坐标模式无法识别 · `E206` 晶胞体积为零 · `E207` 选择性动力学标志非法 · `W211` VASP4 旧格式 · `W212` 缩放因子为负 · `H311` 分数坐标超出 [0, 1)

**KPOINTS** — `E301` k 点数非法 · `E302` 自动模式模式行错误 · `E303` 网格/shift 行错误 · `E304` 声明与实际 k 点数不符 · `E305` line-mode 端点行错误 · `E306` 内容行畸形/错位 · `W311` 权重异常 · `H321` Monkhorst–Pack 偶数网格

## 已知边界情况

- **文件最后一行的 inlay hint**：当文件没有末尾换行时，Zed 不渲染恰好锚定在 buffer 结尾的 hint。vasp-lsp 已正确发送该 hint，是 Zed 不渲染。文件保留末尾换行即可（Zed 默认 `ensure_final_newline_on_save: true` 保存时自动补）——对 VASP 无影响，VASP 读满预期原子数后就不再读取。
- **Hint 级诊断**（H 系规则）不会出现在 Zed 项目诊断面板中（面板只收录 Error 与 Warning），但仍会在编辑器内以浅色下划线和行内诊断呈现。

## 开发

- grammar 维护在独立仓库（`tree-sitter-vasp-incar`、`tree-sitter-vasp-poscar`、`tree-sitter-vasp-kpoints`），在 `extension.toml` 中以 `rev` 锁定。
- 语言服务器为 [`vasp-lsp`](https://github.com/ECHOUniverse/vasp-lsp)（Rust，tower-lsp-server），也可用于其他编辑器。
- 本地调试：对本目录执行 `zed: install dev extension`，用 `zed --foreground` 查看日志；`cargo check --target wasm32-wasip2` 可类型检查胶水层。

[MITNC-1.0](LICENSE) 许可。
