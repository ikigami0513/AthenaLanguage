# Athena Style Guide (`STYLE.md`) — version 1.0

This document has two parts:

- **Part A (normative)** defines the canonical layout that `athena fmt` produces. The formatter tests of the conformance suite (`CONFORMANCE.md` Section 8) check it.
- **Part B (recommended)** gives naming conventions and idioms. The compiler does not enforce them; the standard library, the tutorial, and the conformance corpus follow them.

It applies to `SPEC.md` v1.6 and `EBNF.md`.

## Contents

**Part A — Formatting**

1. Principles of the Formatter
2. Files and Lines
3. Indentation and Blank Lines
4. Spacing
5. Line Breaking
6. Comments
7. Literals
8. Disabling the Formatter
9. Examples

**Part B — Conventions**

10. Naming
11. Declaration Order
12. Documentation
13. Idioms
14. Decisions

---

# Part A — Formatting

## 1. Principles of the Formatter

1. **One canonical form.** Two files with the same tokens and comments format to the same text, whatever their original layout, except where this part explicitly preserves a choice of the author (blank lines inside bodies, trailing comment columns, literal forms).
2. **Meaning never changes.** The formatted file compiles to the same bytecode, apart from the position table. Consequently the formatter **never reorders** anything: declarations, members, imports, arguments, and match arms stay in source order (import order is recorded in the bundle).
3. **Idempotence.** Formatting a formatted file changes nothing.
4. **Only valid files are formatted.** A file with lexer or parser errors is left untouched, and `athena fmt` reports the errors with their codes. `athena fmt --check` exits with code 1 if any file would change, 0 otherwise.
5. **No configuration.** There is no option file; every Athena project has the same layout.

---

## 2. Files and Lines

- UTF-8 without byte order mark, `LF` line endings, exactly one newline at the end of the file.
- No trailing whitespace on any line, except inside multiline string literals, which are never modified.
- **Line width: 100 columns**, counted in Unicode scalars. The width is a target for line breaking (Section 5): a line that cannot be broken (a long string literal, a long name) may exceed it.

---

## 3. Indentation and Blank Lines

- Each block level is indented by **4 spaces**.
- **Top level:** exactly **two** blank lines between top-level declarations (functions, types, traits, module state groups), and between the imports and the first declaration. Consecutive one-line declarations of the same kind (several `comptime` constants, several module `let`, several `type` aliases) may be grouped with no blank line; the formatter keeps zero or one blank line between them as written.
- **Inside types and `impl` blocks:** exactly **one** blank line between members that have a body (methods, constructors, nested `impl` blocks); `attr` declarations without a body may be grouped, keeping zero or one blank line as written.
- **Inside bodies:** blank lines written by the author are kept, collapsed to at most one. Blank lines are removed at the start and at the end of a block.
- Decorators and doc comments stay attached to their declaration: no blank line between a doc comment, its decorators, and the declaration.

---

## 4. Spacing

| Construct | Canonical form |
| :--- | :--- |
| Binary operators, including `and`, `or`, `is`, `as`, `as?`, `catch`, `else` | One space on each side: `a + b`, `x as float`, `load() catch 1` |
| Ranges | No spaces around `..` and `..=`: `0..10`, `1..=n`, `items[a..b]`. When a bound contains a binary operator, one space on each side instead: `a + 1 .. b - 1` |
| Unary operators | No space: `-x`, `~mask`; `not` is followed by one space |
| Prefix keywords | One space: `try load()`, `await ask()`, `spawn patrol()` |
| Commas | No space before, one after: `f(a, b)` |
| Type annotations | No space before `:`, one after: `x: int`; one space on each side of `->` |
| Assignments, defaults, and named arguments | One space on each side of `=`: `x = 1`, `count: int = 0`, `spawn_npc("Goblin", hostile = true)` |
| Compound assignments | One space on each side: `total += 1` |
| Block colons | No space before `:`: `if ready:`, `catch err:`, `else:` |
| Calls, indexing, member access, generic arguments | No space: `f(x)`, `a[i]`, `p.name`, `List[int]`, `t.0` |
| Delimiters | No space inside: `(a, b)`, `[1, 2]`, `{k: v}`, `{}` |
| Dictionary entries | No space before `:`, one after: `{"hp": 10}` |
| Lambdas | `fn(x): x + 1`, `fn[weak self](r): self.done(r)` |
| Decorator arguments | `@JsonName("key")`, no space before `(` |
| `let` markers | One space: `apply_buff(let hero, 3)` |

---

## 5. Line Breaking

When a logical line exceeds 100 columns, the formatter breaks it with these rules, applied from the outermost construct inward until every line fits or nothing more can be broken:

1. **Delimited lists** (arguments, parameters, collection literals, tuples, generic arguments, parenthesized imports): the opening delimiter stays on the first line; each element goes on its own line, indented one level more than the line that opened the delimiter; a **trailing comma** is added after the last element; the closing delimiter goes on its own line at the indentation of the opening line.

   ```
   const reward = compute_reward(
       player.level,
       quest.difficulty,
       bonus_multiplier = 1.5,
   )
   ```

2. **Collapsing:** a delimited list that fits on one line is written on one line, and its trailing comma is removed. A list always collapses when it fits; the author cannot force a break, except through a comment inside the list (a comment forces the broken form) or Section 8.
3. **Long expressions without delimiters** (a chain of `and`, `or`, `+`, `catch`): the formatter wraps the expression in parentheses, then breaks **before** each operator of the outermost level, one operand per line, indented one level more. Adding parentheses never changes meaning.

   ```
   const ready = (
       player.is_alive()
       and quest.state == QuestState.Active
       and inventory.has_room(reward_count)
   )
   ```

4. **Method chains** too long for one line are broken before each `.` of the chain after the first, inside parentheses, by the same rule.
5. **Signatures:** parameters follow rule 1; the return type stays after the closing parenthesis: `) -> Result[Herb, Error]:`.
6. Strings, f-strings, and comments are never split.

---

## 6. Comments

- Line comments are written `// text`, with one space after `//` (added if missing). A comment line keeps the indentation of the code that follows it.
- **Trailing comments:** at least two spaces separate the code from `//`. A trailing comment written further to the right keeps its column, as long as the line stays within the width, so that authors may align comments across lines; otherwise it is moved to two spaces after the code.
- Doc comments are written `/// text`, one space after `///`, directly above the declaration and its decorators.
- Comments that start with `//@` or `//~` (directives and annotations of `CONFORMANCE.md`) get no space after `//`: their text is kept exactly as written.
- Block comments `/* ... */` are kept exactly as written, including their content and line breaks; only their indentation, when they start a line, is adjusted to the surrounding code.

---

## 7. Literals

- **Integers:** the base and the digit separators chosen by the author are kept. Prefixes are lowercase (`0x`, `0b`, `0o`); hexadecimal digits are uppercase: `0xFF_A0`.
- **Floats:** kept as written, with a lowercase exponent: `1.5e3`.
- **Strings and characters:** kept exactly as written, including escapes and raw or multiline forms. The formatter never changes the content of a literal, so a multiline string keeps its lines and indentation.
- **Empty collections:** `[]` and `{}`.

---

## 8. Disabling the Formatter

A region between a line `// fmt: off` and a line `// fmt: on` (at the same indentation level, inside the same block) is kept exactly as written. It serves hand-aligned tables of data. `// fmt: off` without a matching `// fmt: on` extends to the end of the enclosing block. The region must still parse.

---

## 9. Examples

Input:

```
from quests.herbs import Herb,HerbKind
def describe( herb:Herb )->str :
    if herb.kind==HerbKind.Rare and herb.weight>2.0 :
        return f"rare {herb.name}"


    return herb.name
```

Output:

```
from quests.herbs import Herb, HerbKind


def describe(herb: Herb) -> str:
    if herb.kind == HerbKind.Rare and herb.weight > 2.0:
        return f"rare {herb.name}"

    return herb.name
```

---

# Part B — Conventions

## 10. Naming

| Item | Convention | Examples |
| :--- | :--- | :--- |
| Modules and files | `snake_case` | `quests.herb_garden`, `herb_garden.ath` |
| Packages | `snake_case` (a package name is an identifier, since it is imported by that name) | `noise_tools` |
| Types: structs, enums, classes, traits, aliases | `PascalCase` | `Herb`, `QuestState`, `Combatant` |
| Enum variants | `PascalCase` | `QuestState.Active`, `Tree.Pine` |
| Functions, methods, parameters, locals, fields | `snake_case` | `give_gold`, `reward_count`, `attr max_hp` |
| `comptime` constants and `@extern const` | `UPPER_SNAKE_CASE` | `MAX_LEVEL`, `TICK_RATE` |
| Module state (module `let`, `@static attr`) | `snake_case` | `active_count`, `Goblin.spawned` |
| Type parameters | One uppercase letter, or `PascalCase` when the meaning helps | `T`, `K`, `V`, `Item` |
| `comptime` value parameters | `UPPER_SNAKE_CASE` | `Array[T, N]`, `Grid[W, H]` |
| Custom decorators (structs) | `PascalCase` | `@JsonName`, `@Editable` |
| Labels | `snake_case` | `rows:` |

- **Acronyms** are written as words: `HttpClient`, `json_text`, `npc_id`, not `HTTPClient` or `NPCId`.
- **Booleans** read as questions: `is_alive`, `has_room`, `can_trade`.
- **Conversions:** `to_*` for a conversion that cannot fail (`to_str`), `parse_*` or `from_*` returning `Option` or `Result` for one that can.
- **Getters** have no `get_` prefix unless the type also has a `set_` method of the same name: `name()`, but `get_field` / `set_field`.
- **Async functions** have no suffix: `load_level`, not `load_level_async`; the signature says it.
- A leading underscore means **unused** (`_unused`), never "private"; visibility is expressed with decorators.

---

## 11. Declaration Order

Within a module, in this order:

1. doc comment of the module's main declaration, if any;
2. imports, standard library first, then host modules, then packages, then project modules;
3. `comptime` constants and `type` aliases;
4. module state;
5. types, each followed by the free functions closely tied to it;
6. other functions, public before private;
7. `@on_reload` functions;
8. `main`, last, in an entry module;
9. `@test` functions, at the very end.

Within a type: `attr` declarations, then constructors, then `@static` members, then methods, then `impl` blocks.

---

## 12. Documentation

- Every `@public` declaration has a `///` doc comment. Its first line is a sentence that says what the item does or is, in the present tense: `/// Returns the herb at the given position.`
- Further lines document parameters, errors, traps, and costs when they are not obvious: "Traps with `IndexOutOfBounds` if…", "Costs one call per element."
- Doc comments are written in English, like identifiers and diagnostics.

---

## 13. Idioms

- **`const` by default.** Use `let` only for bindings that change; the `W0103` lint points out the others.
- **Flat error handling.** Prefer `try` and early returns with `catch err:` / `else:` to nested `match` on `Result` and `Option`.
- **Single-variant checks** use `if const` (`if const Some(pet) = owner.pet:`), not a `match` with a `_ => pass` arm.
- **Explicit discards** use `_ = expr`, which documents that the value is ignored on purpose.
- **Readonly parameters by default.** Take `let` parameters only when the function must modify the caller's value, and return a new value instead when it reads more clearly.
- **`Cell[T]` sparingly:** only for state shared between closures or objects that no single owner can hold.
- **Small functions over deep nesting:** more than three levels of indentation in one body is a sign to extract a function.
- **Tests next to the code** they test, in the same module, at the end of the file.
- **Mocks** keep the same declaration order as the module they replace.

---

## 14. Decisions

1. Width 100, indentation 4, two blank lines between top-level declarations, one between members.
2. The formatter never reorders anything, including imports, because order is part of the compiled module.
3. Delimited lists always collapse when they fit; a comment inside a list, or `// fmt: off`, keeps it broken.
4. Long expressions are wrapped in added parentheses and broken before operators.
5. Trailing comments keep their column when it fits, so aligned comments survive formatting.
6. `// fmt: off` / `// fmt: on` regions exist for hand-aligned data.
7. Naming conventions are recommendations only: no lint enforces them in v1.