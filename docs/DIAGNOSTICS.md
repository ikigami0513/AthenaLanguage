# Athena Diagnostics (`DIAGNOSTICS.md`) — version 1.0

This document defines the diagnostics of the Athena toolchain: their structure, where they are reported, their output formats, the rules for writing messages, and the catalog of every error and warning code. It covers `SPEC.md` v1.7, `STDLIB.md` v1.4, `BYTECODE.md` 1.0, and `EBNF.md`.

**Normative:** codes, severities, primary positions, the JSON output format, and the stability rules. **Informative:** message wording, human-readable rendering, notes, and help texts. The conformance suite checks only normative parts (`CONFORMANCE.md` Section 5).

## Contents

1. Structure of a Diagnostic
2. Positions
3. Output Formats
4. Message Style
5. Error Recovery and Cascades
6. Code Stability
7. Catalog: Lexer (`E0xxx`)
8. Catalog: Parser (`E1xxx`)
9. Catalog: Resolver (`E2xxx`)
10. Catalog: Type Checker (`E3xxx`)
11. Catalog: Access Modes (`E4xxx`)
12. Catalog: Async and Tasks (`E5xxx`)
13. Catalog: Modules, Toolchain, Tests, Hot Reload (`E6xxx`)
14. Catalog: Bundle Loading (`E7xxx`)
15. Catalog: Warnings (`Wxxxx`)
16. Runtime Traps
17. Decisions

---

## 1. Structure of a Diagnostic

| Part | Required | Normative | Contents |
| :--- | :--- | :--- | :--- |
| Severity | yes | yes | `error` or `warning` |
| Code | yes | yes | `E` or `W` followed by four digits |
| Primary span | yes | yes (its start) | The source range that breaks the rule (Section 2) |
| Message | yes | no | One line, in English (Section 4) |
| Labels | no | no | Secondary spans with a short text: "first borrowed here", "declared here" |
| Notes | no | no | Extra facts: "`Set` has no stable slots" |
| Help | no | no | A suggested fix: "write `_ = save_progress()` to discard it" |

Notes and help have no codes. An error always stops the build (`athena run`, `build`, `test` produce nothing); warnings never do.

---

## 2. Positions

- A position is `(file, line, column)`: the file path relative to the project root, 1-based lines, 1-based columns counted in **Unicode scalars**. A tab counts as one column.
- A span is a start position and an end position (exclusive).
- **Primary span rule:** the primary span covers the **smallest construct that breaks the rule**. The catalog gives, for each code, what this construct is ("Span" column). For a missing construct (a missing `:`, a missing `return`), the span is empty and placed where the construct was expected.
- The conformance suite compares only the **start** of the primary span: line always, column when the test annotation gives one.

---

## 3. Output Formats

Diagnostics are always written to **standard error**, so that a program's standard output stays clean under `athena run`.

### 3.1 Human Format (Informative)

```text
error[E3201]: `V2` does not implement `AddAssign[V2]`
  --> scripts/app/main.ath:12:5
   |
12 |     a += V2(x = 2.0)
   |     ^^^^^^^^^^^^^^^^
   = note: compound assignment always works in place
   = help: implement `AddAssign[V2]`, or write `a = a + V2(x = 2.0)`
```

The format follows the Rust compiler's style. Colors are used only when standard error is a terminal. The summary line `error: 2 errors, 1 warning` ends the output.

### 3.2 JSON Format (Normative)

`--message-format json` is accepted by `athena run`, `build`, `check`, and `test`. Each diagnostic is then one JSON object on its own line (JSON Lines), with no summary line:

```json
{"severity":"error","code":"E3201","message":"`V2` does not implement `AddAssign[V2]`","span":{"file":"scripts/app/main.ath","start":{"line":12,"column":5},"end":{"line":12,"column":21}},"labels":[],"notes":["compound assignment always works in place"],"help":["implement `AddAssign[V2]`, or write `a = a + V2(x = 2.0)`"]}
```

| Field | Type | Contents |
| :--- | :--- | :--- |
| `severity` | `"error"` \| `"warning"` | |
| `code` | string | `E0001` … `W0999` |
| `message` | string | Message text |
| `span` | object | `file`, `start`, `end`; positions are `{line, column}` |
| `labels` | list | `{span, text}` objects |
| `notes`, `help` | lists of strings | |

Diagnostics are printed sorted by file path, then by start position, then by code. This order is part of the format, so that two runs give the same output. Fields may be added in later versions; consumers must ignore unknown fields. The conformance runner and the planned language server read this format.

---

## 4. Message Style

Messages are informative, but every implementation of this repository follows these rules:

1. **English only.** There is no translation mechanism in v1; codes are what tools rely on.
2. One line, starting with a lowercase letter, with no final period.
3. Source names and code are written between backticks: `` `hero` ``, `` `AddAssign[V2]` ``.
4. State the fact, not a judgment: "`x` is already bound in this scope", not "invalid shadowing".
5. Types are printed as written in the source, with aliases kept, and `const` / `self` qualifiers shown.
6. One rule per diagnostic: a message never lists several unrelated problems.
7. Help texts suggest a fix that compiles, written as Athena code when possible.

---

## 5. Error Recovery and Cascades

- **Recovery is required:** the compiler reports every independent error of every file (`CONFORMANCE.md` Section 5.2).
  - The lexer recovers at the next line.
  - The parser recovers at the next statement or declaration of the same indentation level (synchronization on `NEWLINE`, `DEDENT`, and declaration keywords).
  - Name resolution and type checking continue on every declaration that parsed.
- **No cascades:** a name whose declaration failed, an expression whose type could not be computed, and a type that could not be resolved receive the **error type**. The error type is compatible with every type and every trait, and no diagnostic is reported on an expression whose type is the error type, or because of it.
- **One diagnostic per cause:** an unknown name used ten times produces ten `E2001`, one per use; an unknown type in one declaration produces one `E2001`, not one per use of the declaration.
- **Phases:** a file with lexer or parser errors still goes through name resolution and type checking for the declarations that parsed. Bundle load errors (`E7xxx`) come from the VM, never from the compiler.

---

## 6. Code Stability

- A code, once published, keeps its meaning forever. A code that becomes useless (the rule was removed) is **retired**: it stays listed as retired and is never reused.
- A rule may be split into finer codes in a later version; the old code is then retired, and the catalog says which codes replace it.
- Changing the severity of a code (warning → error) is a language change and follows the versioning of `SPEC.md`.
- Within each range, codes are grouped by tens or hundreds by topic; gaps are reserved for future codes of the same topic.

---

## 7. Catalog: Lexer (`E0xxx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E0001` | invalid character `{c}` | The character | EBNF 1 |
| `E0002` | tab character in indentation | The tab | SPEC 0.indentation |
| `E0003` | unindent does not match any outer indentation level | The first token of the line | SPEC 0.indentation, EBNF 2 |
| `E0004` | unterminated string literal | The opening quote | EBNF 1 |
| `E0005` | unterminated block comment | The opening `/*` | SPEC 0.comments |
| `E0006` | invalid character literal: {reason} (empty, several characters, unterminated) | The literal | SPEC 0.char-literals |
| `E0007` | unknown escape sequence `\{c}` | The escape | SPEC 0.escapes |
| `E0008` | invalid Unicode escape: {reason} (no digits, more than six digits, not a Unicode scalar value) | The escape | SPEC 0.escapes |
| `E0010` | integer literal does not fit in `int` | The literal | SPEC 0.integer-literals |
| `E0011` | malformed number literal: {reason} (no digit after `0x`, misplaced `_`, digit out of base) | The literal | SPEC 0.integer-literals |
| `E0012` | a float literal needs digits on both sides of `.` | The literal | SPEC 0.float-literals |
| `E0020` | `{c}` is not allowed inside an f-string expression (`"`, `\`, comment, nested f-string) | The character | SPEC 0.f-strings |
| `E0021` | single `{` or `}` in an f-string; write `{{` or `}}` | The brace | SPEC 0.f-strings |
| `E0022` | empty expression in an f-string | The braces | SPEC 0.f-strings |
| `E0030` | unclosed delimiter `{d}` | The opening delimiter | EBNF 2 |
| `E0031` | unexpected closing delimiter `{d}` | The delimiter | EBNF 2 |
| `E0032` | mismatched closing delimiter: expected `{a}`, found `{b}` | The closing delimiter | EBNF 2 |

---

## 8. Catalog: Parser (`E1xxx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E1001` | expected {expected}, found {found} | The unexpected token | EBNF 3–8 |
| `E1002` | expected `:` before the block | Empty, after the header | EBNF 4 |
| `E1003` | expected an indented block | The first token after the `:` line (used when the block holds nothing at all; `E1004` when it holds only comments) | EBNF 2 |
| `E1004` | block contains only comments; write `pass` | The first token after the block | SPEC 0.pass |
| `E1005` | only one statement is allowed per line | The second statement | SPEC 0.one-statement |
| `E1006` | a decorator must stand alone on its own line | The token after the decorator | SPEC 0.decorator-placement |
| `E1007` | documentation comment is not followed by a declaration | The `///` block | SPEC 0.doc-comments |
| `E1008` | comparison operators cannot be chained | The second operator | SPEC 0.precedence |
| `E1009` | `{op}` is non-associative; add parentheses | The second operator | SPEC 0.precedence |
| `E1010` | `{kw}` is a reserved keyword and cannot be used as a name | The keyword | SPEC 0.keywords |
| `E1011` | invalid assignment target | The target | SPEC 0.assignment, EBNF 5 |
| `E1012` | positional argument after a named argument | The positional argument | SPEC 6.named-arguments |
| `E1013` | wildcard imports are not allowed | The `*` | SPEC 10.explicit-imports |
| `E1014` | mixed `Dict` and `Set` elements in a brace literal | The first element of the other form | SPEC 7.brace-literals |
| `E1015` | `spawn` must be applied to a call | The operand | SPEC 13.spawn |
| `E1016` | `{kw}` without a matching `if` / `try` / loop (`elif`, `else`, `catch`) | The keyword | EBNF 5 |
| `E1017` | `\` line continuation is not supported; wrap the expression in parentheses | The `\` | SPEC 0.one-statement |
| `E1018` | nesting exceeds 256 levels | The construct that reaches level 257 | SECURITY 3.2 |

---

## 9. Catalog: Resolver (`E2xxx`)

### 9.1 Names and Scopes (`E20xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E2001` | cannot find `{name}` in this scope | The name | SPEC 4 |
| `E2002` | `{name}` is already bound in this scope | The new binding | SPEC 4.no-shadowing |
| `E2003` | `{name}` shadows a prelude symbol | The new binding | SPEC 0.prelude |
| `E2004` | `{name}` is declared twice in `{scope}` | The second declaration | SPEC 6.shared-namespace |
| `E2005` | `{name}` is used before its declaration | The use | SPEC 12.nested-functions |
| `E2006` | the pattern name `{name}` matches the constant `{name}`; use a guard to compare | The name in the pattern | SPEC 9.bare-identifiers |
| `E2007` | `break` / `continue` outside of a loop | The keyword | SPEC 5.loops |
| `E2008` | no loop labeled `{label}` encloses this statement | The label | SPEC 5.labels |
| `E2009` | `yield` outside of the body of the generator that owns it | The `yield` keyword | SPEC 13.generators |

### 9.2 Modules and Imports (`E21xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E2101` | module `{path}` not found | The module path | SPEC 10.module-paths |
| `E2102` | module `{path}` is not available on this host | The module path | SPEC 10.allowed-modules |
| `E2103` | `{name}` is not exported by `{module}` | The name | SPEC 10.visibility |
| `E2104` | `{module}` is used without being imported | The qualified name | SPEC 10.explicit-imports |
| `E2105` | package name `{name}` collides with {what} | The dependency entry of `athena.toml` | SPEC 1.packages |
| `E2106` | cyclic {what}: {chain} (`comptime` definition, inheritance, trait bound, supertrait, value containment) | The first declaration of the cycle | SPEC 10.circular-imports |
| `E2107` | private type `{type}` in a public signature | The type in the signature | SPEC 10.private-in-public |

### 9.3 Decorators and Declarations (`E22xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E2201` | unknown decorator `@{name}` | The decorator | SPEC 0.decorators |
| `E2202` | `@{name}` cannot be applied to {target} | The decorator | SPEC 0.decorators, 14 |
| `E2203` | `@{name}` is applied twice | The second decorator | SPEC 0.decorators |
| `E2204` | conflicting decorators `@{a}` and `@{b}` | The second decorator | SPEC 0.decorators |
| `E2205` | module state must be `@private` or `@public(get)` | The decorator | SPEC 4.module-state |
| `E2206` | a declaration without a body must be `@abstract`, `@extern`, or in a trait | The declaration | SPEC 6.bodyless |
| `E2207` | a method without `self` must be `@static` | The method name | SPEC 6.static |
| `E2208` | `@static` member `{name}` called on an instance | The call | SPEC 6.static |
| `E2209` | overriding `{name}` must be written in `impl {Parent}:` | The method name | SPEC 6.overrides |
| `E2210` | invalid module state initializer: expected a `comptime` expression, an empty collection, or `None` | The initializer | SPEC 4.module-state |
| `E2211` | `@intrinsic` is reserved for the standard library | The decorator | SPEC 0.intrinsic (E1) |
| `E2212` | `{name}` is the name of a built-in decorator and cannot be declared | The declared name | SPEC 0.reserved-decorator-names (E1) |

### 9.4 Calls and Effects (`E23xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E2301` | `{kw}` must be parenthesized here | The `try` / `await` / `spawn` expression | SPEC 0.effect-parenthesization |
| `E2302` | unknown named argument `{name}` | The argument name | SPEC 6.named-arguments |
| `E2303` | argument `{name}` is passed twice | The second argument | SPEC 6.named-arguments |
| `E2304` | missing argument `{name}` | The call's argument list | SPEC 6.named-arguments |
| `E2305` | `{n}` arguments given, `{m}` expected | The call's argument list | SPEC 6 |

---

## 10. Catalog: Type Checker (`E3xxx`)

### 10.1 Types and Conversions (`E30xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E3001` | expected `{expected}`, found `{found}` | The expression | SPEC 0 |
| `E3002` | cannot mix `int` and `float`; convert with `as` | The operator | SPEC 0.no-implicit-conversions |
| `E3003` | condition must be `bool`, found `{type}` | The condition | SPEC 0.no-truthiness |
| `E3004` | cannot convert `{from}` to `{to}` with `as` | The `as` expression | SPEC 0.as |
| `E3005` | cannot infer the type of this literal; add a type annotation | The literal | SPEC 7.contextual-typing |
| `E3006` | this literal is a `{form}` literal, but `{type}` is expected | The literal | SPEC 7.brace-literals |
| `E3007` | `Array[{t}, {n}]` expects {n} elements, found {m} | The literal | SPEC 7.array-size |
| `E3008` | cannot infer the type of `{name}` | The binding | SPEC 4 |
| `E3009` | cannot infer type arguments of `{name}`; write them explicitly | The call | SPEC 11 |
| `E3010` | `{type}` expects {n} type arguments, found {m} | The type | SPEC 11 |
| `E3011` | {operation} overflows while evaluating a `comptime` constant | The operator | SPEC 4.comptime, SECURITY 3.2 |

### 10.2 Members and Traits (`E31xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E3101` | no field or method `{name}` on `{type}` | The member name | SPEC 6 |
| `E3102` | `{type}` does not implement `{trait}` | The expression or type argument requiring it | SPEC 6.traits, 11 |
| `E3103` | missing method `{name}` in `impl {trait}` | The `impl` header | SPEC 6.traits |
| `E3104` | `{name}` is not a member of `{trait}` | The method name | SPEC 6.traits |
| `E3105` | the signature of `{name}` does not match `{trait}` | The method signature | SPEC 6.traits |
| `E3106` | ambiguous call to `{name}`: declared by `{a}` and `{b}`; disambiguate with `as` | The member name | SPEC 6.method-conflicts |
| `E3107` | ambiguous implementation of `{trait}` for these arguments | The call | SPEC 6.several-implementations |
| `E3108` | `{type}` implements `{trait}` twice with the same type arguments | The second `impl` header | SPEC 6, 8.arithmetic-traits |
| `E3109` | trait `{trait}` cannot be used as a type (not object-safe: {reason}) | The type | SPEC 11.object-safety |
| `E3110` | `{type}` overrides `Equatable` but does not implement `Hashable` | The `impl Equatable` header | SPEC 8.equality |
| `E3111` | cannot instantiate abstract class `{type}` | The construction | SPEC 6 |
| `E3112` | `{type}` does not implement abstract method `{name}` | The class name | SPEC 6 |
| `E3113` | cannot override `@final` method `{name}` | The overriding method | SPEC 6.final |
| `E3114` | cannot inherit from `@final` class `{type}` | The parent in the header | SPEC 6.final |

### 10.3 Operators and Structs (`E32xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E3201` | `{type}` does not implement `{AddAssign}[{rhs}]` | The compound assignment statement | SPEC 8.add-assign |
| `E3202` | no implementation of `{trait}[{rhs}, …]` for `{type}` (operator `{op}`) | The operator | SPEC 8.arithmetic-traits |
| `E3203` | `{struct}` is `@no_memberwise` and declares no `@constructor` | The struct name | SPEC 8.no-memberwise |
| `E3204` | `{struct}` has no memberwise constructor | The construction | SPEC 8.no-memberwise |
| `E3205` | missing field `{name}` in the construction of `{struct}` | The construction | SPEC 8.memberwise |
| `E3206` | payload fields of an enum cannot be accessed directly; use a pattern | The field access | SPEC 9.no-direct-field-access |
| `E3207` | `str` cannot be indexed; use `chars()`, `byte_at()`, or a byte-range slice | The index expression | SPEC 7.strings |

### 10.4 Results, Options, and Flow (`E33xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E3301` | unused `Result`; propagate it with `try`, handle it with `catch`, or discard it with `_ =` | The expression statement | SPEC 3.unused-values |
| `E3302` | `try` on a `{a}` in a function returning `{b}`; convert with `.ok()` or `.ok_or()` | The `try` expression | SPEC 2 |
| `E3303` | `try` outside of a function returning `Result` or `Option` | The `try` expression | SPEC 2 |
| `E3304` | cannot convert error `{from}` to `{to}`: no `From[{from}]`, no common trait | The `try` expression | SPEC 2.error-conversion |
| `E3305` | this block must diverge (`return`, `break`, `continue`, or `unreachable`) | Empty, at the end of the block | SPEC 3.block-divergence |
| `E3306` | missing `return` on some paths | Empty, at the end of the function | SPEC 2 |
| `E3307` | `{name}` may be used before being assigned | The use | SPEC 4 |
| `E3308` | a lambda expected to return `void` cannot discard a `Result` | The lambda body | SPEC 12.discarded-lambda-results |

### 10.5 Enums and Patterns (`E34xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E3401` | non-exhaustive `match`: {missing} not covered | The `match` keyword | SPEC 9.exhaustiveness |
| `E3402` | a `match` on `{type}` must end with a `_` arm | The `match` keyword | SPEC 9.mandatory-wildcard |
| `E3403` | variant `{name}` has no discriminant | The variant | SPEC 9.discriminants |
| `E3404` | discriminant {n} is used twice in `{enum}` | The second variant | SPEC 9.discriminants |
| `E3405` | this pattern cannot match a value of type `{type}` | The pattern | SPEC 9.patterns |

### 10.6 Classes and Construction (`E35xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E3501` | field `{name}` is not initialized on every path of this constructor | Empty, at the end of the constructor | SPEC 6.definite-initialization |
| `E3502` | `self` is used before all fields are initialized | The use of `self` | SPEC 6.definite-initialization |

### 10.7 Extern Declarations (`E36xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E3601` | `Slice` cannot cross the `@extern` boundary | The type in the signature | SPEC 15.extern-boundary |
| `E3602` | an `@extern` declaration cannot have a body | The `:` | SPEC 15.extern |

---

## 11. Catalog: Access Modes (`E4xxx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E4001` | cannot assign to `{name}`: it is a `const` binding | The assignment target | SPEC 4 |
| `E4002` | cannot modify `{place}` through a readonly path | The modified place | SPEC 4.readonly-views |
| `E4003` | cannot call `let self` method `{name}` through a readonly path | The method name | SPEC 4.readonly-views |
| `E4004` | cannot pass `{place}` as a `let` argument: it is readonly | The argument | SPEC 8.let-parameters |
| `E4005` | missing `let` marker for the `let` parameter `{param}` | The argument | SPEC 8.call-site-marker |
| `E4006` | `let` marker on the readonly parameter `{param}` | The `let` marker | SPEC 8.call-site-marker |
| `E4007` | `{a}` and `{b}` overlap; two `let` arguments of one call must be distinct places | The second argument | SPEC 8.exclusivity |
| `E4008` | module state `{name}` cannot be passed as a `let` argument | The argument | SPEC 4.module-state (B22) |
| `E4009` | cannot return this value as `self {type}`: it is not derived from `self` | The returned expression | SPEC 4.self-return (C6) |
| `E4010` | `for let` is not allowed over `{type}`{reason} | The collection expression | SPEC 5.for-let |
| `E4011` | cannot bind the payload mutably: the matched value is readonly | The pattern binding | SPEC 5.conditional-bindings |
| `E4012` | cannot copy an impure value out of a readonly path; use `.clone()` or `const` | The pattern binding or expression | SPEC 4.copying-out, 5.conditional-bindings |
| `E4013` | `{name}` cannot be captured: {reason} (value-type `let` parameter, reassigned `let` parameter, slice, value-type `let` local) | The use inside the closure | SPEC 12.forbidden-captures |
| `E4014` | `self` cannot be captured in a `let self` method of a struct or enum | The use inside the closure | SPEC 12.capture-rules |
| `E4015` | a slice cannot escape: {reason} (returned, stored, captured) | The slice expression | SPEC 7.slices-non-escaping |
| `E4016` | `{name}` is readable but not writable outside of `{module}` (`@public(get)`) | The assignment target | SPEC 8.public-get, 4.module-state |
| `E4017` | compound assignment target is not mutable | The target | SPEC 8.add-assign |

---

## 12. Catalog: Async and Tasks (`E5xxx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E5001` | call to async function `{name}` must be awaited or spawned | The call | SPEC 13.async |
| `E5002` | `await` outside of an `async` function; use `spawn` | The `await` expression | SPEC 13.async |
| `E5003` | `let` parameters of `async` functions must be of reference type | The parameter | SPEC 8.async-let |
| `E5004` | cannot reassign the `let` parameter `{name}` of an `async` function | The assignment target | SPEC 8.async-let |
| `E5005` | `async` methods with `let self` are allowed only in classes | The method name | SPEC 13 (B21) |
| `E5006` | `{name}` must {be / not be} `async`, as in `{declaration}` | The method name | SPEC 13.async-methods (C5) |
| `E5007` | a constructor cannot be `async` | The `async` keyword | SPEC 13.async-methods (E5) |
| `E5008` | invalid `spawn` argument: a slice cannot be passed to a task | The argument | SPEC 13.spawn-arguments |
| `E5009` | a generator cannot be `async` | The `async` keyword | SPEC 13.generators (A61) |

---

## 13. Catalog: Modules, Toolchain, Tests, Hot Reload (`E6xxx`)

### 13.1 Entry Points and Hooks (`E60xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E6001` | no `main` function in the entry module `{module}` | Empty, at the start of the module | SPEC 1.entry-points |
| `E6002` | invalid signature for `main`: {reason} | The signature | SPEC 1.entry-points |
| `E6003` | hook parameter `{name}`: `let` parameters of hooks must be of reference type | The parameter | SPEC 1.hooks |

### 13.2 Project and Packages (`E61xx`)

Diagnostics on `athena.toml` and `athena.lock` have spans in those files.

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E6101` | invalid manifest: {reason} | The faulty key | SPEC 1.manifest |
| `E6102` | cannot fetch dependency `{name}`: {reason} | The dependency entry | SPEC 1.packages |
| `E6103` | `athena.lock` does not match `athena.toml` | The dependency entry | SPEC 1.packages |
| `E6104` | `{construct}` requires bundle format {version}; the target is {target} | The construct | BYTECODE 15.2 |

### 13.3 Tests and Mocks (`E62xx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E6201` | invalid `@test` function: {reason} (parameters, return type) | The signature | SPEC 16 |
| `E6202` | mock `{mock}` lacks `{name}` declared by `{module}` | Empty, at the start of the mock | SPEC 16.mock-conformity (C9) |
| `E6203` | `{name}` in mock `{mock}` does not match the signature in `{module}` | The mock declaration | SPEC 16.mock-conformity (C9) |
| `E6204` | `{name}` exists only in the mock `{mock}` and can be used only by tests | The use | SPEC 16.mock-conformity (C9) |

### 13.4 Hot Reload (`E63xx`)

Reported by `athena check --previous <dir>`, and returned by the VM in its reload rejection with the same code.

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `E6301` | field `{name}` of `{type}` was added without a default | The field | SPEC 15.hot-reload |
| `E6302` | the type of field `{name}` of `{type}` changed | The field | SPEC 15.hot-reload |
| `E6303` | discriminant {n} of `{enum}` was removed while values may use it | The enum name | SPEC 15.hot-reload (C4) |
| `E6304` | the type of module state `{name}` changed | The declaration | SPEC 15.hot-reload |

Each of these is accepted if the type implements `Migratable` (except `E6304`).

---

## 14. Catalog: Bundle Loading (`E7xxx`)

Reported by the VM when loading a bundle (`BYTECODE.md` Section 13), in its load error. The position is a **bytecode position** `(module, function, offset)`, or `(bundle)` for container errors, instead of a source position.

| Code | Message (template) | Check |
| :--- | :--- | :--- |
| `E7101` | not an Athena bundle (bad magic) | Container |
| `E7102` | unsupported bundle format {found}; this VM supports {supported} | Container |
| `E7103` | content hash mismatch | Container |
| `E7104` | invalid or non-canonical payload encoding | Container |
| `E7105` | bundle exceeds a structural limit: {limit} | Container |
| `E7201` | {table} index {i} out of range | Structural |
| `E7202` | jump target is not an instruction boundary | Structural |
| `E7203` | backward jump that is not a `LoopBack` | Structural |
| `E7204` | undefined opcode or operation code {code} | Structural |
| `E7205` | truncated instruction | Structural |
| `E7301` | stack heights differ at a join point ({a} and {b}) | Stack |
| `E7302` | stack underflow | Stack |
| `E7303` | stack height {h} exceeds `max_stack` {m} | Stack |
| `E7401` | local {slot} may be read before being written | Initialization |
| `E7402` | uninitialized field read outside of construction | Initialization |
| `E7501` | extern `{name}` is not registered by the host | Extern and capabilities |
| `E7502` | extern `{name}` is registered with another signature | Extern and capabilities |
| `E7503` | required module `{name}` is not registered | Extern and capabilities |
| `E7504` | the bundle requires capability `{name}` | Extern and capabilities |

The first failing check stops loading: a load error reports exactly one code.

---

## 15. Catalog: Warnings (`Wxxxx`)

| Code | Message (template) | Span | Rule |
| :--- | :--- | :--- | :--- |
| `W0001` | unused value of type `{type}`; discard it with `_ =` | The expression statement | SPEC 3.unused-values |
| `W0002` | copying `{type}` shares its reference fields ({fields}) | The copied expression | SPEC 8.shallow-copies |
| `W0003` | unreachable `match` arm | The arm's pattern | SPEC 9.exhaustiveness |
| `W0101` | unused local binding `{name}`; name it `_` or `_{name}` | The binding | This document |
| `W0102` | unused import `{name}` | The imported name | This document |
| `W0103` | `{name}` is declared `let` but never modified; use `const` | The binding | This document |
| `W0104` | unreachable code | The first unreachable statement | This document |
| `W0105` | unused private function `{name}` | The function name | This document |

- `W0001`–`W0099` are warnings required by `SPEC.md`; `W0100` and above are lints defined by this document.
- A local binding whose name starts with `_` never triggers `W0101`.
- In v1 there is no way to silence or promote a warning individually. Warnings never change the bytecode.

---

## 16. Runtime Traps

Runtime errors are not diagnostics: they are `VmTrap` kinds (SPEC Section 15, `BYTECODE.md` Section 7), identified by name (`IntegerOverflow`, `IndexOutOfBounds`, …), with a message and a stack trace whose positions come from the position table. The conformance suite identifies them by kind and line (`CONFORMANCE.md` Section 4.1). A trap is printed by `athena run` on standard error as:

```text
trap[IntegerOverflow]: integer overflow in `+`
  at app.main.main (scripts/app/main.ath:7:11)
```

followed by one `at` line per frame. This rendering is informative.

---

## 17. Decisions

1. Notes and help texts have no codes; the conformance suite compares notes by line only (`CONFORMANCE.md` Section 5.1).
2. Diagnostics go to standard error; `--message-format json` gives JSON Lines, sorted by file, position, and code.
3. The primary span is the smallest construct that breaks the rule; each code names it.
4. The error type absorbs every follow-up error, so no cascade is ever reported.
5. Codes are never reused; obsolete codes are retired.
6. Five lints are added (`W0101`–`W0105`); they cannot be silenced individually in v1.
7. Bundle load errors use bytecode positions and stop at the first failing check.
8. There is no `athena explain` command in v1; this document is the reference for every code.