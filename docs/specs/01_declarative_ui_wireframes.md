# Technical Specification: Declarative UI Wireframes & Mockups Engine (joaju-wireframe)

- **Ticket:** #1 (linked to joaju#59)
- **Branch:** `feat/1-wireframe-engine`
- **Standard:** GOST DD-TDD v1.1.0
- **Status:** Phase 9: Concluído (closes #1)

---

## 1. Overview & Scope

This specification defines **`joaju-wireframe`**, a pure Rust satellite crate for parsing and rendering declarative user interface wireframes and mockups.

It replaces the legacy dependence on PlantUML Salt (and its required JVM / Kroki environment) by compiling declarative UI descriptions directly into:
1. Publication-grade Typst layout primitives (`#grid`, `#rect`, `#box`, `#stroke`, `#fill`);
2. Scalable, standalone vector SVG for CLI, preview, and web integrations.

---

## 2. Architecture & Pipeline

```mermaid
flowchart TD
    SRC["Source Text (Salt & Modern syntax)"] --> LEX["Lexer: window headers, rows, cells, widgets"]
    LEX --> PARSE["AST Parser: WireframeDiagram (Window, Tabs, Grid Matrix)"]
    PARSE --> REND_TYP["Typst Generator (#grid, #rect, #box)"]
    PARSE --> REND_SVG["SVG Generator (<svg>, <rect>, <text>)"]
```

---

## 3. Declarative Syntax

### 3.1 Window Containers & Grid Matrix
- `{+ ... }` or `{ ... }` with optional window title string e.g. `{+ "Título" ... }`.
- Columns separated by `|`.
- Rows delimited by line breaks.
- Horizontal dividers: `--`, `==`, `---`.

### 3.2 Standard & Contemporary Widgets
- Buttons: `[ Botão ]`
- Text Inputs: `"Conteúdo"` ou `" "`
- Checkboxes: `[X] Ativo`, `[ ] Inativo`
- Radio Buttons: `(X) Opção A`, `( ) Opção B`
- Droplists: `^Selecione uma opção^`
- Tabs: `{/ Geral | Segurança | Notificações }`
- Badges: `<Tag: Produção>`
- Toggles: `(O)` (ligado), `(!)` (desligado)
- Progress Bars: `[========.. 80%]`

---

## 4. Test Suite & Acceptance Criteria (GOST DD-TDD)

1. **Unit & Integration Tests (`tests/test_wireframe.rs`):**
   - Parse and render simple form with buttons and inputs.
   - Parse and render Salt window containers with checkboxes, radios, droplists, toggles and progress bars.
   - Parse and render tabbed headers.
   - Render standalone SVG.
2. **Quality Gates:**
   - Strict `cargo fmt` formatting.
   - Zero warnings on `cargo clippy --all-targets -- -D warnings`.
   - 100% compliance on `cccp check`.
3. **Registro de Fases do DD-TDD:**
   - [x] Fase 1 (Ticket): #1
   - [x] Fase 2 (Branch): `feat/1-wireframe-engine`
   - [x] Fase 3 (Spec): Especificação técnica elaborada
   - [x] Fase 4 (Red Test): Testes em `tests/test_wireframe.rs`
   - [x] Fase 5 (Green Implement): Parser e renderizador de wireframes
   - [x] Fase 6 (Refactor): Limpeza e migração de container CI
   - [x] Fase 7 (Mutation Test): Validação de erros
   - [x] Fase 8 (Quality Gate): Conformidade Gosplan
   - [x] Fase 9 (Finish & Close): Concluído (closes #1)
