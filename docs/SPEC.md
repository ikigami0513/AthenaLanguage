# Athena Language Specification (`SPEC.md`) — v1.10

This document specifies **Athena**, a statically typed, embeddable, and standalone scripting language compiled to **bytecode** and executed on a lightweight, sandboxed **Virtual Machine (VM)** written in Rust.

It combines Python's indentation-based readability, Rust-inspired static typing (`comptime`, `const`, `let`, strict signatures, local type inference, readonly views), Zig-inspired flat, explicit error handling (`Result`, `try`, `catch`, `defer`, `errdefer`, `Option`, `else`), Swift-inspired `inout` parameters, and Lua-inspired stackful coroutines. The compiler and VM are pure Rust and target both native hosts (standalone CLI, game servers) and WebAssembly (`wasm32`) runtimes, with **bit-identical script behavior** across both.

The standard library is specified separately in `STDLIB.md`, the compiled form (bundles, opcodes, fuel costs, compatibility) in `BYTECODE.md`, the complete grammar in `EBNF.md`, error and warning codes in `DIAGNOSTICS.md`, the Rust embedding API in `EMBEDDING.md`, the security model in `SECURITY.md`, and the conformance suite in `CONFORMANCE.md`. This document only names the `std` modules and the prelude.

> **Changes since v1.9:**
> - **Toolchain:** `athena check` accepts the path of a single file, `--parse-only`, and has defined exit codes; `--previous` is listed in the command table (Section 1). The language does not change.

> **Changes since v1.8:**
> - **Determinism:** the seeded hash algorithm (SipHash-1-3 over a canonical encoding of the value) and object identity numbers (Section 8); the exact text form of floats (Section 15).

> **Changes since v1.7:**
> - **Toolchain:** `capabilities` in `athena.toml`, recorded in the bundle and checked at load time; format of `athena.lock`.

> **Changes since v1.6** (points E, found while writing `stdlib/prelude.ath` and `stdlib/reflect.ath`):
> - **Declarations:** `@intrinsic` for declarations implemented by the compiler, allowed only in the toolchain's `stdlib/` files; names of built-in decorators cannot be declared (E1).
> - **Readonly views:** `self T` in the parameter types of function-typed parameters, `self` on any return type built by the method, and `self T` / `const T` as tuple elements (E2, E3); `const T` allowed as a type argument of `Generator`.
> - **Generics:** constraints specific to one method exist only for intrinsic declarations in v1; `where` clauses are planned after v1 (E4).
> - **Async:** `@static` methods may be `async`; only constructors may not (E5).
> - **Prelude:** discriminants of `Option` (`None = 0`, `Some = 1`) and `Result` (`Ok = 0`, `Err = 1`) (E6); `Generator.next()` is callable through a readonly view (E8); `TaskError` implements `Error` (E9).
> - **Reflection:** the declarations of `std.reflect` are always known to the compiler and its types always present in the VM (E7).

> **Changes since v1.5** (decisions of `EBNF.md` Section 10, now normative):
> - **Lexical rules:** block comments do not nest; only a `///` that starts a line is a doc comment; tabs are allowed between tokens; `\0` and `\'` escapes, unknown escapes rejected; float literals need digits on both sides of the point.
> - **Syntax:** `spawn` follows the precedence and placement rules of `try` and `await`; parenthesized multi-line imports; `catch:` without an error name; the first element of a brace literal decides between `Dict` and `Set`; labeled `break` / `continue` written `break label`.
> - **Toolchain:** `athena asm` and `athena disasm` (`BYTECODE.md` Section 16); `--message-format json` for diagnostics (`DIAGNOSTICS.md`).
> - **Embedding:** `vm.call` returns `Suspended(task)`, not a ticket; the API is specified in `EMBEDDING.md`.

> **Changes since v1.4** (encart IDs refer to the v1.4 tutorial review):
> - **Closures:** a `let` parameter of reference type may be captured in synchronous and asynchronous functions alike, provided the function never reassigns it (D1).

> **Changes since v1.3** (encart IDs refer to the v1.3 tutorial review):
> - **Mutability:** closed definition of a value "derived from `self`" for `self T` (C6); `IterableMut[T]` and `for let` over user collections (C2).
> - **Operators:** compound assignment on user types requires `AddAssign` / `SubAssign` / `MulAssign` / `DivAssign` and always works in place (C3).
> - **Structs:** a memberwise constructor for every struct, unless `@no_memberwise` (C1).
> - **Enums and hot reload:** variants are matched by discriminant during migration (C4).
> - **Async:** virtual, abstract, and trait methods may be `async`; `async` is part of the signature (C5).
> - **Lambdas:** a value returned by a lambda expected to return `void` is discarded, except a `Result` (C7).
> - **Tests:** imports used only by `@test` functions are removed from builds (C8); mock modules are checked against the real declarations, and their extra members are visible to tests only (C9).

> **Changes since v1.2** (encart IDs refer to the v1.2 tutorial review):
> - **Scoping:** shadowing is checked against visible bindings only; sibling blocks may reuse a name (B6).
> - **Mutability:** `const T` defined for every type (B15); `self T` return qualifier (B20); `for let` loops that write through to the collection (B14); `Cell[T]` accepts any `T` (B9); module state cannot be passed as a `let` argument (B22); `async` `let self` reserved to classes (B21).
> - **Collections:** implicit `List` / `Array` → `Slice` conversion for arguments (B13).
> - **Enums:** discriminants mandatory on **every** variant, payload variants included (B18).
> - **Types and traits:** `is` / `as?` toward traits (B19); arithmetic traits with an output type `Add[R, O]`, open to classes (A36), and several implementations of one generic trait (B17); `comptime` struct and enum constants (B7); `float.min` / `float.max` follow the total order (B5).
> - **Functions and closures:** default values belong to the original declaration (B11); `attr` defaults are arbitrary expressions (B33); capture of `let` reference parameters of async functions (B34); weak capture `fn[weak self]` (B24).
> - **Errors:** `errdefer` reacts only to `Err` and cancellation (B12); `try` / `await` without parentheses in conditions (B10).
> - **Tasks and host:** `task.on_done` (B35); `VmEvent::TicketCancelled` (B25); `let` reference parameters in host hooks (B32); generic `@extern` classes (B23); `@on_reload` (B31).
> - **Toolchain:** `--hash-seed` with a default of 0 (B1); exit codes limited to `0..=255` (B2); test doubles for `@extern` modules and a test clock (B26); tests inside the tested module (B27).
> - **Other:** multiline string normalization before interpolation (B4); `@public(get)` for module state (B8); memberwise constructors ignore `@public(get)` (B16); `BYTECODE.md` announced (B30). Module state (A14) and earlier-parameter defaults (A21) are no longer provisional.

> **Changes since v1.1** (encart IDs refer to the v1.1 tutorial review):
> - **Syntax:** one statement per line, one decorator per line (A8); multiline and raw strings (A5); stricter f-string expressions (A6); `///` doc comments (A7); new keywords `defer`, `errdefer`, `is`, `type`; no negative integer literal (A9).
> - **Types and operators:** `int.MIN` / `int.MAX`, float constants and methods (A9, A10); IEEE operators vs. total order for `compare` (A11); `try` / `await` parenthesization rule (A12); complete `as` table, `bool as int`, `char.offset` (A13); `never` type for `return` / `break` / `continue` (A75); `as?` and `is` (A42); type aliases (A17).
> - **Bindings and state:** `const` always initialized, definite assignment for `let` (A15); no shadowing anywhere (A15); closed list of `comptime` expressions (A16); module-level `let` and `@static attr` (A14); `Cell[T]` (A50); `Weak[const T]` and `const T` inside `Option` / `Result` / `Weak` (A47).
> - **Errors:** `defer` / `errdefer` (A23); unconsumed `Result` is an error (A24); `if const` / `if let` / `while const` / `while let` (A25); `assert` / `unreachable` (A26); `Error` trait (A27); `From.from` renamed `from_value` (A4).
> - **Data types:** contextual typing of literals (A28); `dict[k] = v` inserts (A29); `Array.filled` / `Array.from_fn` (A30); `Set[T]` in the prelude (A31); complete collection reference (A32); memberwise struct constructors (A34); shallow-copy rule for impure value types (A35); arithmetic traits (A36); `@public(get)` (A37); mandatory discriminants for unit-only enums (A38); named variant fields in patterns (A39); prelude names banned as variant names (A40); `_` arm mandatory on `str` / `int` / `float` matches (A41); `Range[T]` type (A19).
> - **OOP and generics:** class headers list only the parent class (A43); shared constructor / static namespace (A44); supertraits (A45); generic non-virtual methods (A52); constructor type inference (A53); "index-or-instantiate" AST node (A51).
> - **Functions:** default parameters are arbitrary expressions evaluated per call (A21); lambda type inference (A55); capture of `self` in `let self` class methods (A54); nested function rules (A56).
> - **Concurrency:** `let` arguments of reference type to `spawn` and async functions (A49, A57); FIFO start of spawned tasks (A59); cancellation unwinds through `defer` / `errdefer` (A60); `Task.race`, `Task.all`, `with_timeout` (A58); no async generators (A61).
> - **Toolchain and host:** CLI, `athena.toml`, `athena.lock`, Git packages (A1, A62); `main` return types and exit codes, `std.env.args` (A2); explicit `std` imports (A3); `std` declared in `.ath` files (A63); public signatures cannot mention private types (A64); `@test` (A65); reflection additions (A66–A69); hash seed as a VM input (A70); `@extern` boundary table (A71); fuel cost model (A72); hot reload rules (A73); stack traces and debug info (A74); all examples compile (A46).

## Core Syntax Foundation

| Element | Rule | Example |
| :--- | :--- | :--- |
| **Source Files** | UTF-8 files with the `.ath` extension; 1 file = 1 module | `scripts/engine/math.ath` |
| **Block Structure** | Significant indentation, `:` delimiters, one statement per line | `def foo():` |
| **Comments** | `//` line, `/* */` block, `///` documentation | `/// Heals the target.` |
| **Variables** | Explicit `comptime`, `const`, or `let` keyword; optional type annotation | `const msg = "Hello"` |
| **Functions** | Explicit parameter and return types (`void` implied if omitted) | `def add(a: int, b: int) -> int:` |
| **Parameterized Types** | Square brackets `[...]` | `Result[int, Error]` |
| **Entry Point** | Standalone `main()` / `async main()` or `@public` hooks invoked by the host VM | `def main() -> Result[void, Error]:` |
| **Error Handling** | `Ok(...)` / `Err(...)`, prefix `try`, `catch`, `defer`, `errdefer` | `const x = try f()` / `f() catch 0` |
| **Concurrency** | Cooperative stackful coroutines scheduled by the VM | `await wait_seconds(1.0)` |
| **Execution Model** | Statically type-checked, compiled to bytecode, executed by a sandboxed VM | Native host & WASM host |

---

## 0. Lexical Rules, Primitive Types, Prelude, and Operators

### Lexical Conventions, Indentation, and Literals

- **Indentation (Spaces Only):** Blocks are delimited by `:` followed by increased indentation (`INDENT` / `DEDENT` tokens). Indentation must use ASCII spaces; tab characters (`\t`) in leading indentation are a compile-time lexing error. Between tokens, tabs are ordinary whitespace. Indentation and newlines are ignored inside `(...)`, `[...]`, and `{...}` delimiters.
- **One Statement per Line:** A logical line holds exactly one statement. There is no statement separator: `a = 1; b = 2` is a compile-time error. There is no `\` line continuation; long expressions are wrapped in parentheses.
- **Empty Blocks (`pass`):** Indented blocks cannot be empty. Use the `pass` statement explicitly when an empty body is intended.
- **Comments:** Single-line comments use `// ...`; block comments use `/* ... */`. Block comments do not nest: the first `*/` closes the comment, even if it contains another `/*`.
- **Documentation Comments (`///`):** Only a `///` that is the first token of its line is a doc comment; `////` (four or more slashes) is an ordinary comment, and a `///` after code on the same line is an ordinary comment too. One space directly after `///` is removed from the text. One or more consecutive `///` lines placed immediately before a declaration (before its decorators) attach to that declaration. They are stored in the `CompiledModule` metadata and exposed by `std.reflect` through `docstring() -> Option[str]`. A `///` block that is not followed by a declaration is a compile-time error.
- **Identifiers:** ASCII alphanumeric plus `_`, starting with a letter or `_`.
- **Integer Literals:** Decimal (`42`), hexadecimal (`0xFF`), binary (`0b1010`), and octal (`0o17`). Underscores are allowed as digit separators (`1_000_000`, `0xFF_FF`). A literal that does not fit in `i64` is a compile-time error. There are no negative literals: `-5` is the unary `-` applied to `5`. Consequently `-9223372036854775808` is a compile-time error; use `int.MIN`.
- **Float Literals:** `3.14`, `0.5`, `1_000.0`, `1.5e3`, `2.0e-4`. A float literal always contains a `.` or an exponent. A `.` must have digits on both sides: `1.` and `.5` are compile-time errors (write `1.0` and `0.5`).
- **Character Literals:** Single-quoted Unicode scalar values (`'a'`, `'é'`, `'\n'`, `'\''`, `'\u{1F98A}'`).
- **Escape Sequences:** Character literals and non-raw strings accept exactly `\n`, `\t`, `\r`, `\0`, `\\`, `\'`, `\"`, and `\u{...}` (one to six hexadecimal digits naming a Unicode scalar value). Any other escape is a compile-time error.
- **String Literals:** Double-quoted strings support the escape sequences above and concatenation via `+` (or `+=` on `let` bindings).
- **Raw Strings (`r"..."`):** No escape sequence is processed; `\` is a literal character. A raw string cannot contain `"`.
- **Multiline Strings (`"""`, `r"""`, `f"""`):** Triple-quoted strings may span several lines. `"""` processes escapes, `r"""` is raw, and `f"""` is an f-string. Three normalization rules apply, in order:
  1. A newline immediately following the opening `"""` is removed.
  2. If the closing `"""` stands alone on its line, the whitespace before it is removed, but the newline that precedes that line is kept.
  3. The longest common run of leading spaces shared by all non-blank lines is removed from every line.

  Normalization applies to the literal text **before** interpolation, so an interpolated value containing newlines never changes the indentation removed. Tab characters are allowed inside the content of a multiline string; they never count as common indentation.
- **String Interpolation (`f"..."`):** Python-style f-strings embed expressions inside `{expr}` (use `{{` and `}}` for literal braces). Embedded expressions must evaluate to a primitive (`int`, `float`, `bool`, `str`, `char`) or a type implementing `Printable`. An embedded expression cannot contain a `"` character, a `\` character, a comment, or another f-string (the Python < 3.12 rule). Format specifiers (such as `:.2f`) are not supported; use `std.text`.

```
def intro(name: str) -> str:
    return f"""
        Welcome, {name}.
        The citadel awaits.
        """
// intro("Aria") == "Welcome, Aria.\nThe citadel awaits.\n"

def roster(names: List[str]) -> str:
    const sep = ", "
    return f"Party: {names.join(sep)}"
    // f"Party: {names.join(", ")}"     // compile-time error: '"' inside an f-string expression

const pattern = r"\d+\.\d+"
```

- **Decorator Placement:** Each decorator stands alone on its own line, directly above the declaration it annotates or above another decorator. Placing a decorator on the same line as another decorator or as the declaration is a compile-time error.

```
// Valid
@public
@constructor
def new(self, x: float, y: float):
    pass

@public
attr x: float = 0.0

// Compile-time errors
// @public @constructor def new(self, x: float, y: float):
// @public attr x: float = 0.0
```

### Reserved Keywords and Decorators

#### Hard Keywords (49)

Recognized directly by the lexer and forbidden as variable, function, parameter, field, label, or type identifiers:

| Category | Keywords |
| :--- | :--- |
| **Control Flow** | `if`, `elif`, `else`, `while`, `for`, `in`, `break`, `continue`, `return`, `match`, `pass` |
| **Error Handling** | `try`, `catch`, `defer`, `errdefer` |
| **Concurrency** | `async`, `await`, `yield`, `spawn` |
| **Declarations & Modules** | `comptime`, `const`, `let`, `def`, `fn`, `attr`, `class`, `struct`, `enum`, `trait`, `impl`, `type`, `import`, `from`, `as` |
| **Booleans, Logic & Type Tests** | `true`, `false`, `and`, `or`, `not`, `is` |
| **OOP & Self References** | `self`, `Self`, `super` |
| **Primitive Types** | `int`, `float`, `bool`, `str`, `char`, `void` |

- **Wildcard Token:** `_` is reserved as a pattern wildcard and as the discard target (`_ = f()`). It cannot be used as a regular variable name.
- **`as?`:** The token `as?` (no space) is the checked downcast operator.

#### Reserved for Future Versions

Rejected as identifiers by the lexer in v1 so future features remain backwards-compatible:

- `unsafe`

#### Built-in Decorators (`@...`)

Lowercase decorators are reserved for compiler built-ins (unknown lowercase decorators are a compile-time error):

- `@public`, `@public(get)`, `@private`, `@protected`, `@abstract`, `@final`, `@constructor`, `@static`, `@extern`, `@decorator`, `@test`, `@on_reload`, `@no_memberwise`, `@intrinsic`

- **`@intrinsic`:** Marks a declaration implemented by the compiler and the VM (`List`, `Option`, `print`, ...). It is allowed **only** in the standard library files shipped with the toolchain (`stdlib/`); anywhere else it is a compile-time error. An `@intrinsic` declaration has no body, may use `never` in its signature, and may carry constraints that apply to one method only (Section 11). Callers type-check against it exactly like an ordinary declaration.
- **Reserved Decorator Names:** The names of the built-in decorators (`public`, `private`, `protected`, `abstract`, `final`, `constructor`, `static`, `extern`, `decorator`, `test`, `on_reload`, `no_memberwise`, `intrinsic`) cannot be declared as the name of a type, trait, alias, function, or `comptime` constant, so a user declaration can never be mistaken for a built-in decorator. They remain valid as names of locals, parameters, and fields.

User-defined metadata decorators use imported `@decorator struct` types (Section 14) and follow standard module symbol resolution (`@Table(name = "players")`, `@Serialize`).

### Built-in Primitive Types

| Type | VM Representation (Rust) | Notes |
| :--- | :--- | :--- |
| **`int`** | `i64` | 64-bit signed integer; default type for integer literals |
| **`float`** | `f64` | 64-bit IEEE 754 floating-point; default type for float literals |
| **`bool`** | `bool` | Strict boolean literals: `true`, `false` |
| **`char`** | `char` | Unicode scalar value (`'a'`, `'\u{1F98A}'`) |
| **`str`** | Immutable UTF-8 string | String literals live in the bytecode constant pool |
| **`void`** | `()` | Implicit return type when `-> Type` is omitted |

- **Raw Binary Data & Host Conversions:** Fixed-width integer and float types (`u8`, `u32`, `f32`, etc.) are intentionally excluded from the core language. Raw byte buffers are handled by the standard library `Bytes` type (`std.bytes`, backed by `Vec<u8>` on the VM heap), and host bindings (`@extern`) perform any width narrowing or range checks at the Rust boundary.
- **The `never` Type:** `return`, `break`, `continue`, and calls to `unreachable(...)` are expressions of type `never`. A `never` expression is compatible with every type, so it may appear as a branch of an `if` or `match` expression or as an `else` / `catch` fallback (`const x = opt else return`). `never` cannot be written in user type annotations in v1.

### Integer Arithmetic

- **Constants:** `int.MIN` (`-9223372036854775808`) and `int.MAX` (`9223372036854775807`).
- **Overflow Traps:** Signed `int` arithmetic (`+`, `-`, `*`, unary `-`, `int.MIN / -1`, `int.MIN % -1`) checks for overflow at runtime and raises `VmTrap::IntegerOverflow` rather than wrapping silently.
- **Division and Remainder:** `/` on `int` truncates toward zero; `%` on `int` takes the sign of the dividend (Rust semantics). Both raise `VmTrap::DivisionByZero` on a zero divisor.
- **Euclidean Division:** `a.div_euclid(b)` and `a.rem_euclid(b)` always return a non-negative remainder, which is the correct choice for grid and tile coordinates with negative values (`(-1).rem_euclid(16) == 15`).
- **Explicit Overflow Behaviors (methods on `int`):**
  - `wrapping_add`, `wrapping_sub`, `wrapping_mul`, `wrapping_neg`, `wrapping_shl` — two's complement wrapping (for hashing and checksums).
  - `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `checked_shl` — return `Option[int]`.
  - `saturating_add`, `saturating_sub`, `saturating_mul` — clamp to `int.MIN` / `int.MAX`.
  - `abs`, `pow(exp: int)`, `min`, `max`, `clamp(lo, hi)`, `signum`, `count_ones`, `leading_zeros`, `trailing_zeros` (`abs` and `pow` trap on overflow).
- **Bitwise Operators:** `&`, `|`, `^`, `~` (bitwise NOT), `<<`, `>>`. `>>` is an arithmetic (sign-preserving) shift; logical right shift is `x.lshr(n)`. A shift amount outside `0..=63` raises `VmTrap::InvalidShift`. `<<` does not check for overflow of shifted-out bits (use `checked_shl` when needed).

### Float Arithmetic

- **Constants:** `float.INFINITY`, `float.NAN`, and `float.EPSILON` (the difference between `1.0` and the next representable `f64`, 2⁻⁵² ≈ `2.22e-16`). Negative infinity is written `-float.INFINITY`.
- **Operations:** `/` on `float` performs IEEE 754 division. `%` on `float` performs `fmod` (result takes the sign of the dividend).
- **Methods on `float`:**

| Method | Returns | Notes |
| :--- | :--- | :--- |
| `abs()`, `signum()` | `float` | `signum` returns `1.0`, `-1.0`, or `NaN` |
| `floor()`, `ceil()`, `trunc()`, `fract()` | `float` | |
| `round()` | `float` | Half away from zero (`2.5 → 3.0`, `-2.5 → -3.0`) |
| `round_even()` | `float` | Half to even (`2.5 → 2.0`) |
| `sqrt()` | `float` | `NaN` for negative inputs |
| `min(other)`, `max(other)` | `float` | Total order (`NaN` is the largest value): `1.0.max(float.NAN)` is `NaN`, `1.0.min(float.NAN)` is `1.0` |
| `clamp(lo, hi)` | `float` | Traps with `VmTrap::InvalidArgument` if `lo > hi` or either bound is `NaN` |
| `lerp(to, t)` | `float` | `self + (to - self) * t` |
| `is_nan()`, `is_infinite()`, `is_finite()` | `bool` | |
| `total_cmp(other)` | `Ordering` | Same as `compare` |

- **`std.math` Summary:** Constants `PI`, `TAU`, `E`; trigonometry `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`; exponentials `exp`, `ln`, `log2`, `log10`, `pow`, `hypot`; conversions `to_radians`, `to_degrees`. All are bit-identical across platforms (Section 15). The full list is in `STDLIB.md`.

### Comparisons on `float`

- **Operators follow IEEE 754:** `==`, `!=`, `<`, `<=`, `>`, `>=`. Therefore `NaN == NaN` is `false` and `-0.0 == 0.0` is `true`.
- **`compare` follows the IEEE 754 total order** (Rust's `f64::total_cmp`): `-NaN < -Infinity < ... < -0.0 < 0.0 < ... < Infinity < NaN`. Therefore `NaN.compare(NaN) == Ordering.Equal` and `(-0.0).compare(0.0) == Ordering.Less`.
- **Collections use `compare`:** `sort`, `sort_by` with `compare`, `min`, `max`, `Heap`, and `Comparable` bounds always use the total order, so sorting a list containing `NaN` is deterministic.
- `float` is not `Hashable`.

### Numeric Conversions (`as`) and Strictness

- **No Implicit Conversions or Truthiness:** Mixing `int` and `float` in arithmetic or comparisons (e.g., `1 + 2.5`) is a compile-time error. Conditions in `if`, `elif`, and `while` strictly require `bool`.
- **Allowed `as` Conversions (exhaustive list):**

| From | To | Behavior |
| :--- | :--- | :--- |
| `int` | `float` | Nearest representable value |
| `float` | `int` | Truncates toward zero; `NaN`, infinities, and out-of-range values raise `VmTrap::InvalidFloatToIntCast` |
| `char` | `int` | Unicode scalar value |
| `bool` | `int` | `false → 0`, `true → 1` |
| Unit-only `enum` | `int` | Its discriminant (Section 9) |
| Class | Ancestor class | Upcast (always succeeds) |
| Any type | Implemented trait | Trait view (always succeeds) |

  Every other pair is a compile-time error. Conversions in the other direction go through functions that can fail: `char.from_int(n) -> Option[char]`, `QuestState.from_int(n) -> Option[QuestState]`, `x as? Merchant -> Option[Merchant]`.
- **`char.offset(n: int) -> Option[char]`:** Returns the scalar `n` positions away (`'a'.offset(2) == Some('c')`), or `None` if the result is not a valid scalar.
- **Checked Downcast (`as?`) and Type Test (`is`):** `x as? T` returns `Option[T]`: `Some` if the dynamic type of `x` is `T` or a subtype of `T`, `None` otherwise. `x is T` returns `bool`. `T` may be a class, a struct or enum implementing the static type of `x` when that type is a trait, or **any object-safe trait**: `entity is Tradeable` and `entity as? Tradeable` test the traits implemented by the dynamic type of `x`. The access mode is preserved: a readonly `x` yields a readonly result.

```
for entity in entities:
    if const merchant = entity as? Merchant:
        merchant.open_shop()
    elif entity is Npc:
        print("A villager")
```

- **Note on `as`:** The `as` operator is used for explicit conversions (`x as float`), for parent/trait view disambiguation (`(self as Entity).activate()`), and for import aliases.

### Built-in Prelude

The following non-keyword symbols are pre-registered in the root symbol table of every module without an explicit `import`. Shadowing them in user code, including as enum variant names, is rejected at compile time.

- **Types:** `Result`, `Option`, `Array`, `Slice`, `List`, `Dict`, `Set`, `Range`, `Cell`, `Weak`, `Generator`, `Task`, `TaskError`, `Ordering`.
- **Constructors:** `Ok(...)`, `Err(...)`, `Some(...)`, `None`.
- **Intrinsic Functions:** `print(value)`, `assert(cond, msg)`, `unreachable(msg)`.
- **Traits:**

| Trait | Contract | Auto-implemented for |
| :--- | :--- | :--- |
| **`Printable`** | `def to_str(self) -> str` | Primitives, tuples/collections of `Printable` |
| **`Equatable`** | `def equals(self, other: Self) -> bool` (overrides `==` / `!=`) | Every type (structural, content, or identity equality; Section 8) |
| **`Hashable`** | `def hash(self) -> int` | `int`, `bool`, `char`, `str`, tuples, enums and structs whose fields are all `Hashable`; classes (by identity) |
| **`Comparable`** | `def compare(self, other: Self) -> Ordering` (enables `<`, `<=`, `>`, `>=`) | `int`, `float`, `char`, `str`, tuples of `Comparable` (lexicographic) |
| **`Cloneable`** | `def clone(self) -> Self` (deep copy) | Pure value types, `List` / `Dict` / `Set` / `Array` / tuples of `Cloneable`; opt-in for `class` |
| **`Iterable[T]`** | `def iter(self) -> Generator[self T]` (enables `for x in value`; elements follow the receiver's access mode) | `Array`, `Slice`, `List`, `Dict` (yields `(K, V)`), `Set`, `Range` |
| **`IterableMut[T]`** | `trait IterableMut[T]: Iterable[T]` with `def slot_count(self) -> int`, `def slot_get(self, i: int) -> self T`, `def slot_set(let self, i: int, value: T)` (enables `for let x in value` on value-type elements) | `Array`, `Slice`, `List` |
| **`From[E]`** | `@static def from_value(value: E) -> Self` (error conversion in `try`) | `T: From[T]` (identity) |
| **`Error`** | `trait Error: Printable` with `def cause(self) -> Option[Error]` (default: `None`) | `str` |
| **`Add[R, O]`**, **`Sub[R, O]`**, **`Mul[R, O]`**, **`Div[R, O]`** | `def add(self, rhs: R) -> O` (and `sub`, `mul`, `div`) | — (Section 8) |
| **`Neg`** | `def neg(self) -> Self` | — (Section 8) |
| **`AddAssign[R]`**, **`SubAssign[R]`**, **`MulAssign[R]`**, **`DivAssign[R]`** | `def add_assign(let self, rhs: R)` (and `sub_assign`, `mul_assign`, `div_assign`); enables `+=` and the like, in place | — (Section 8) |
| **`Validatable`** | `def validate(self) -> Result[void, Error]` (run after reflective construction) | — |
| **`Migratable`** | `@static def migrate(old: ReflectObject) -> Result[Self, Error]` (hot reload) | — |

- **`Ordering`:** Unit-only enum `Ordering.Less = -1`, `Ordering.Equal = 0`, `Ordering.Greater = 1`.
- **`print(value)`:** Compiler-recognized intrinsic accepting exactly one `Printable` value. Output is delegated to the host runtime (stdout in standalone CLI, host logger/callback when embedded).
- **`assert(cond: bool, msg: str)`:** Raises `VmTrap::AssertionFailed(msg)` when `cond` is `false`. Removed by `athena build --release` (the condition is not evaluated).
- **`unreachable(msg: str) -> never`:** Always raises `VmTrap::Unreachable(msg)`. Never removed, because its `never` type is relied upon by the type checker.

### Type Aliases (`type`)

A module-level `type` declaration names an existing type. The alias is transparent: it is the same type, not a new one. Aliases are not generic in v1 and follow module visibility rules.

```
@public
type Grid = Dict[(int, int), Tile]

type Waypoints = List[Vec2]
```

### Assignment Statements

Assignment (`=`) and compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=`, `>>=`) are **statements only** (they do not evaluate to a value):

- `+=` works on `int`, `float`, and `str`.
- `-=`, `*=`, `/=`, `%=` work on `int` and `float`.
- `&=`, `|=`, `^=`, `<<=`, `>>=` work on `int` only.
- On a `struct`, `enum`, or `class`, `+=`, `-=`, `*=`, `/=` are allowed **only** if the type of the target implements `AddAssign[R]`, `SubAssign[R]`, `MulAssign[R]`, or `DivAssign[R]` (Section 8), and they always modify the target in place. Implementing `Add` does not make `+=` available.
- The target must be a mutable place (Section 4), types must match strictly, and the target expression (e.g., `scores[idx] += 1`) is evaluated exactly once.
- A compound assignment on a missing `Dict` key raises `VmTrap::MissingKey`.
- **Tuple destructuring assignment** is allowed on `let` bindings: `(a, b) = (b, a)`.
- **Discard:** `_ = expr` evaluates `expr` and drops its value. It is the only way to ignore a `Result` (Section 3).

### Operators and Precedence

From highest (1) to lowest (16) precedence:

| Level | Category | Operators | Associativity | Notes |
| :---: | :--- | :--- | :--- | :--- |
| **1** | Postfix | `f(...)`, `a[i]`, `a.b`, `t.0` | Left | Calls, indexing/slicing/instantiation, member and tuple field access |
| **2** | Prefix Unary | `-x`, `~x` | Right | Numeric negation, bitwise NOT |
| **3** | Multiplicative | `*`, `/`, `%` | Left | |
| **4** | Additive | `+`, `-` | Left | `+` also concatenates `str` |
| **5** | Shift | `<<`, `>>` | Left | `int` only |
| **6** | Bitwise AND | `&` | Left | `int` only |
| **7** | Bitwise XOR | `^` | Left | `int` only |
| **8** | Bitwise OR | `\|` | Left | `int` only |
| **9** | Cast / View / Type Test | `x as T`, `x as? T`, `x is T` | Non-associative | Applies to the whole arithmetic/bitwise expression on its left |
| **10** | Range | `..`, `..=` | Non-associative | Used in `for` loops, slices, range values, and range patterns |
| **11** | Comparison | `==`, `!=`, `<`, `<=`, `>`, `>=` | Non-associative | Chaining (`a < b < c`) is a compile-time error |
| **12** | Logical NOT | `not x` | Right | Lower than comparisons (`not a == b` is `not (a == b)`) |
| **13** | Logical AND | `and` | Left | Short-circuiting, strict `bool` operands |
| **14** | Logical OR | `or` | Left | Short-circuiting, strict `bool` operands |
| **15** | Prefix Effects | `try x`, `await x`, `spawn f(...)` | Right | See the parenthesization rule below |
| **16** | Fallback | `catch`, `else` | Right | `a() catch b() catch 0` parses as `a() catch (b() catch 0)` |

Because bitwise operators bind tighter than comparisons, `flags & MASK == 0` parses as `(flags & MASK) == 0`.

**Parenthesization of `try`, `await`, and `spawn`:** A `try`, `await`, or `spawn` expression may be written without parentheses if and only if it forms one of the following:

- the complete right-hand side of a binding, an assignment, or a `return`;
- a complete call argument;
- a complete element of a collection or tuple literal;
- a complete expression statement;
- the complete condition of an `if`, `elif`, or `while`;
- the complete right-hand side of an `if const`, `if let`, `while const`, or `while let`.

Everywhere else, including as part of a larger condition and as the left operand of `catch` / `else`, it must be parenthesized.

```
const level = try load_level()              // complete right-hand side
return Ok(try raw.parse_int())              // complete argument
try player.give_gold(10)                    // complete expression statement
const sum = (try load_value()) + 1          // 'try load_value() + 1' is a compile-time error
const choice = (await ask_choice(p, opts)) else 0
const guard = spawn patrol(npc)             // complete right-hand side
(spawn patrol(npc)).on_done(log_end)        // 'spawn patrol(npc).on_done(...)' is a compile-time error
if await confirm(p):
    pass
```

**Expression-level control flow** (`if` expressions, `match` expressions, and `fn` lambdas, Sections 5, 9, and 12) are not operators: they may appear only as the complete right-hand side of a binding, assignment, or `return`, as a call argument, or inside parentheses.

**Parsing of `a[b](c)`:** Indexing and explicit generic instantiation share the postfix `[...]` form (`handlers[0](event)` vs. `max_value[int](a, b)`, `Pair[int, str].new(...)`). The parser produces a neutral **index-or-instantiate** AST node; the resolver decides which one it is once symbols are known (Section 16).

```
comptime MAX_HEALTH: int = 100
comptime CRIT_MULTIPLIER: float = 1.5
comptime FLAG_BURNING: int = 1 << 0
comptime FLAG_FROZEN: int = 1 << 1

def compute_damage(base: int, is_crit: bool, flags: int) -> int:
    let dmg = base
    if is_crit:
        const scaled: float = (base as float) * CRIT_MULTIPLIER
        dmg = scaled as int
    if flags & FLAG_FROZEN != 0:
        dmg = dmg / 2
    return dmg

// Explicit parentheses enforced by precedence rules:
// const val = (-x as float) * 2.0          ('-x as float * 2.0' is a compile-time error)
// const ok = a < b and b < c               ('a < b < c' is a compile-time error)
```

---

## 1. Entry Points, Toolchain, and Projects

### Entry Points

Standalone scripts define `main` in the entry module. Embedded scripts can also expose any `@public` function directly to the host engine (a **hook**). A hook may declare `let` parameters of **reference type** only: the host passes them as mutable handles, and nothing is written back. A `let` parameter of a value type in a hook is a compile-time error.

`main` (sync or `async`) takes no parameters and returns one of:

| Return type | Exit code |
| :--- | :--- |
| `void` | `0` |
| `int` | The returned value |
| `Result[void, E]` | `Ok()` → `0`; `Err(e)` → prints `e` to stderr, exit code `1` |
| `Result[int, E]` | `Ok(n)` → `n`; `Err(e)` → prints `e` to stderr, exit code `1` |

`E` must implement `Error`. A `VmTrap` that terminates `main` prints the trap and its stack trace and exits with code `2`. An exit code outside `0..=255` (returned as `int` or as `Ok(n)`) raises `VmTrap::InvalidArgument`, hence exit code `2`, on every platform.

Command-line arguments are read with `std.env.args() -> List[str]`, which returns only the arguments that follow `--` on the command line.

```
// File: scripts/app/hello.ath — synchronous entry point
def main():
    const msg = "Hello world"
    print(msg)
```

```
// File: scripts/app/greet.ath — fallible entry point with arguments
from std.env import args

def main() -> Result[void, Error]:
    const argv = args()
    const name = argv.get(0) else "stranger"
    print(f"Hello {name}")
    return Ok()
```

```
// File: scripts/app/wait.ath — asynchronous entry point
from std.time import sleep

async def main() -> Result[void, Error]:
    await sleep(0.5)
    print("Done")
    return Ok()
```

### Command-Line Toolchain (`athena`)

| Command | Role |
| :--- | :--- |
| `athena run [module] [--hash-seed n] [-- args...]` | Compiles the project in memory and runs `main` of the given module (default: `entry` in `athena.toml`). The hash seed is `0` unless `--hash-seed` is given |
| `athena build [--release]` | Compiles the project to a bytecode bundle (`.athc`, serde + postcard) loadable by any embedded VM. `--release` removes `assert` calls |
| `athena check [path] [--parse-only] [--previous <dir>]` | Parses and type-checks the project, or only the given `.ath` file, without producing output. `--parse-only` stops after the parser; `--previous` adds the hot reload checks (Section 15) |
| `athena test [path] [--hash-seed n]` | Runs the `@test` functions of the whole project, or only those of the given `.ath` file (Section 16). The hash seed is `0` unless `--hash-seed` is given |
| `athena fmt [--check]` | Rewrites source files in canonical form; `--check` only reports differences |
| `athena add <git-url> [version]` | Adds a dependency (see Packages) |
| `athena asm <file.athasm> -o <file.athc>` | Assembles a bundle from its textual form, without verification (`BYTECODE.md` Section 16) |
| `athena disasm <file.athc>` | Prints a bundle in its textual form (`BYTECODE.md` Section 16) |

Diagnostics are written to standard error. `athena run`, `build`, `check`, and `test` accept `--message-format json`, which prints one JSON object per diagnostic; codes, positions, and formats are defined in `DIAGNOSTICS.md`.

**`athena check`:**

- **Exit code:** `1` if at least one error is reported, `0` otherwise. Warnings do not change it.
- **Single file:** `athena check path/to/file.ath` checks that file alone, as a library module: it needs no `main`, and `athena.toml` is not read. The prelude and the `std` modules are available; the other modules of a project are not. Diagnostics give the file path as written on the command line.
- **`--parse-only`:** Runs only the lexer and the parser. Imports are not followed, and names and types are not checked. It reports every `E0xxx` and `E1xxx` error, with the same codes, positions, and order as a complete check, and no warning. Without a path, it parses every `.ath` file under the module root of the project, mocks included and dependencies excluded; an invalid manifest is still reported (`E6101`). It cannot be combined with `--previous`.

### Project Manifest (`athena.toml`)

```toml
[package]
name = "aegis_quests"
version = "0.3.0"
root = "scripts"        # module root: scripts/quests/reward.ath is module quests.reward
entry = "app.main"      # module whose main() 'athena run' starts
capabilities = ["std.reflect.private"]   # optional: capabilities the bundle requires to load

[dependencies]
noise = { git = "https://github.com/someone/athena-noise", version = "1.2.0" }
```

### Packages

- **Sources:** A dependency is any Git repository whose releases are tagged with semantic versions (`v1.2.0` or `1.2.0`). Any Git URL is accepted.
- **`athena add <url>`:** Adds the latest release. **`athena add <url> <version>`:** Adds exactly that version, or fails with an error if no such tag exists.
- **Required Capabilities:** `capabilities` in `[package]` lists the capabilities without which the program cannot work. The compiler adds `std.reflect` when a module imports `std.reflect`. The list is recorded in the bundle, and a VM that does not grant one of them refuses to load it (`E7504`) instead of failing later at the first reflective access. An unknown name is an error of the manifest (`E6101`).
- **Lock File:** `athena.lock` records the exact commit hash of every direct and transitive dependency. It is generated by `athena add` and must be committed.
- **Lock File Format:** `athena.lock` is TOML, generated by `athena add`, never edited by hand:

  ```toml
  # Generated by athena add. Do not edit by hand.
  lock-version = 1

  [[package]]
  name = "noise"
  version = "1.2.0"
  source = "git+https://github.com/someone/athena-noise"
  commit = "3f9c2e1b7a4d5c6e8f0a1b2c3d4e5f60718293a4"
  checksum = "sha256:9b1d..."
  dependencies = ["vecmath"]
  ```

  - One `[[package]]` entry per direct and transitive dependency, sorted by `name`, so that the same project always produces the same file.
  - `commit` is the commit of the version tag. `dependencies` lists the names of the packages this one depends on directly.
  - `checksum` is the SHA-256 of the package content: for every `.ath` file and the package's `athena.toml`, sorted by relative path (byte order, `/` as separator), the path in UTF-8, a zero byte, the file length as 8 little-endian bytes, then the file bytes. `.git` and every other file are excluded.
  - `E6103` is reported when a dependency of `athena.toml` has no entry or another version, when an entry is no longer used, when fetched content does not match its `checksum`, or when the file is missing while the project has dependencies.
  - `lock-version` is `1` in v1; a toolchain refuses a lock file of a version it does not know.
- **Storage:** Installed packages never live in the project tree. They are stored in a per-user cache (`~/.athena/packages/<name>/<version>/`).
- **Imports:** A package is imported by the `name` declared in its own `athena.toml`: `from noise.perlin import Perlin`. A package name that collides with a top-level module directory of the project, with `std`, or with a registered host module is a compile-time error.
- **Version Conflicts:** If two dependencies require different versions of the same package, `athena add` and the compiler fail with an explicit error. There is no automatic resolution in v1.

---

## 2. Producing and Propagating a `Result`

Fallible functions explicitly return `Ok(value)` or `Err(error)`. The prefix `try` unwraps the inner value on success or immediately returns the error to the caller.

Error types should implement the `Error` trait. Since `str` implements `Error`, `Result[T, str]` and `Err("message")` remain valid, and a `str` error converts implicitly to `Error`.

```
def validate_level(level: int) -> Result[int, Error]:
    if level <= 0:
        return Err("Level must be strictly positive")
    return Ok(level)

def load_quest_level(quest_id: str) -> Result[int, Error]:
    const raw_data = try fetch_quest_data(quest_id)  // Early return on Err
    const parsed = try raw_data.parse_int()          // Early return on Err
    const level = try validate_level(parsed)         // Early return on Err
    return Ok(level)
```

### Error Conversion in `try`

Inside a function returning `Result[U, E2]`, `try` applied to a `Result[T, E1]` converts the error as follows, in order:

1. `E1 == E2`: no conversion.
2. `E2` is a trait type (typically `Error`) implemented by `E1`: implicit upcast.
3. `E2: From[E1]`: converted with `E2.from_value(err)`.
4. Otherwise: compile-time error; convert explicitly with `map_err` or a `catch` block.

```
enum QuestError:
    NotFound(id: str) = 10
    Parse(msg: str) = 20

    impl Printable:
        def to_str(self) -> str:
            return match self:
                QuestError.NotFound(id = i): f"quest not found: {i}"
                QuestError.Parse(msg = m): f"parse error: {m}"

    impl Error:
        pass

    impl From[str]:
        @static
        def from_value(value: str) -> Self:
            return QuestError.Parse(value)

def load_quest(id: str) -> Result[int, QuestError]:
    const raw = try fetch_quest_data(id)   // Result[str, str] -> converted via From[str]
    return Ok(try raw.parse_int())
```

- `try` on a `Result` inside an `Option`-returning function (or vice versa) is a compile-time error. Convert explicitly with `.ok()` (`Result` → `Option`) or `.ok_or(err)` (`Option` → `Result`).

### `Result` and `Option` Methods

`is_ok`, `is_err`, `is_some`, `is_none`, `ok`, `err`, `ok_or`, `map`, `map_err`, `and_then`, `unwrap_or`, `unwrap_or_else`. Combinators take function values (Section 12). There is intentionally no panicking `unwrap()`: absence and errors are always handled through `try`, `catch`, `else`, `match`, `if const`, or a fallback.

---

## 3. Consuming a `Result`: `catch`, Cleanup, and Assertions

The `catch` keyword either provides a single-line fallback value or isolates error handling inside a dedicated block, keeping the happy path unindented.

```
def main():
    // Inline fallback: uses 1 if load_quest_level returns an Err
    const fallback_level = load_quest_level("tutorial") catch 1

    // Block handling: captures the error, handles it, and exits early
    const boss_level = load_quest_level("citadel_boss") catch err:
        print(err)
        return

    print(fallback_level)
    print(boss_level)
```

### Block Divergence Rule (`catch:` and `else:`)

- **In Bindings and Expressions (`const x = expr catch err:`):** Every execution path inside the error block **must diverge** (`return`, `break`, `continue`, or a call to `unreachable`). Falling through the end of the block is a compile-time error, guaranteeing that `x` is always initialized on the following lines.
- **As a Standalone Statement (`expr catch err:`):** When used without assigning a value (for example on a `Result[void, E]` call), the block is **not required to diverge**.
- **Without an Error Name (`catch:`):** When the block does not use the error, the name may be omitted: `expr catch:`. The divergence rules are the same.

```
def save_progress() -> Result[void, Error]:
    return Err("Disk full")

def run_tick():
    const level = load_quest_level("boss") catch err:
        print(err)
        return

    save_progress() catch err:
        print(f"Warning: {err}")

    save_progress() catch:                  // the error is not needed
        print("Saving failed")

    print(level)
```

### Unused Values

- An expression statement whose value is a `Result` that is neither propagated (`try`), handled (`catch`), bound, nor explicitly discarded (`_ = ...`) is a **compile-time error**.
- Ignoring any other non-`void` value (including `Option` and `Task`) produces a **warning**. Write `_ = f()` to discard it explicitly.

```
// save_progress()          // compile-time error: unused Result
_ = save_progress()         // explicit discard
```

### Cleanup: `defer` and `errdefer`

- **`defer`:** `defer <statement>` or `defer:` followed by a block. The deferred code runs when the enclosing block exits by any path: falling through, `return`, `break`, `continue`, `try` propagation, divergence inside `catch:` / `else:`, or task cancellation (Section 13).
- **`errdefer`:** Same syntax. The code runs only if the enclosing **function** exits by returning `Err(...)` (explicitly or through `try`) while the `errdefer` is in scope, or if the task is cancelled. Returning `None` from an `Option` function is a normal result and never triggers `errdefer`.
- **Order:** Pending `defer` and `errdefer` blocks run in reverse declaration order (LIFO), innermost block first.
- **Traps:** Neither runs when execution halts with a `VmTrap`.
- **Restrictions:** A deferred body cannot leave itself (`return`, `break`, `continue`, `try`), cannot `await` or `yield`, and must handle any `Result` it produces (`catch`). It reads variables as they are when it runs, not when it was declared.

```
async def cutscene(player: PlayerHandle) -> Result[void, Error]:
    player.set_input_locked(true)
    defer player.set_input_locked(false)      // always runs, even on cancellation

    const actor = try spawn_actor("elder")
    errdefer:
        actor.despawn()                       // only if the cutscene fails or is cancelled

    await play_dialogue(actor, "intro")
    try give_reward(player)
    return Ok()
```

---

## 4. Mutability, Bindings, Module State, and Readonly Views

Variables use a three-keyword model separating compile-time constant folding from runtime mutability.

| Keyword | Scope & Evaluation | Initializer | Reassignment | Mutation Through the Binding |
| :--- | :--- | :--- | :--- | :--- |
| **`comptime`** | Module-level, folded during bytecode compilation | Required | Forbidden | Forbidden |
| **`const`** | Local, runtime binding providing a **deep readonly view** | Required | Forbidden | Forbidden |
| **`let`** | Local or module-level, runtime mutable binding | Optional (local only) | Allowed | Allowed |

### Rules

- **Compile-Time Constants (`comptime`):** Declared at module level only. The initializer is restricted to a closed list of expressions: literals; other `comptime` constants; arithmetic and bitwise operators on `int` and `float`; `+` on `str`; `as` conversions; tuples and `Array` literals built from these; memberwise constructors of pure structs whose arguments are themselves `comptime` (`Vec2(x = 0.0, y = 0.0)`); and unit variants of enums (`QuestState.Locked`). Other function calls, other constructor calls, and collection literals other than `Array` are not allowed in v1.
- **Runtime `const`:** A `const` binding must be initialized at its declaration, from any runtime expression. It cannot be reassigned, and nothing reachable through it can be mutated.
- **Explicit `let`:** Use `let` whenever a variable needs to be reassigned or when an object's internal state needs to be modified through it.
- **Deferred Initialization (`let` only):** A local `let` may be declared without an initializer if it has an explicit type annotation. There is no implicit default value. Definite-assignment analysis rejects the program if **any** path can read the variable before assigning it.
- **Block Scoping:** Every binding is scoped to the block that declares it. A variable declared inside an `if` branch is not visible after the `if`.
- **No Shadowing:** A binding cannot reuse the name of a binding that is **visible** where it is declared, that is, a binding of the same block or of an enclosing block (parameters included). This applies to every kind of binding: `const`, `let`, parameters, loop variables, pattern bindings, lambda parameters, labels, and nested `def` names. Sibling blocks may reuse a name, because a binding ends with its block: two successive `for item in ...` loops, two lambdas `fn(a, b)`, two `match` arms that bind `n`, or two `catch err:` blocks are all valid. A loop variable is not visible after its loop.

```
let label: str
if score > 90:
    label = "S"
elif score > 70:
    label = "A"
else:
    label = "B"
print(label)

// Usually clearer:
const tier = if score > 90: "S" else: "B"

// const x = 1
// if ok:
//     let x = 2           // compile-time error: 'x' is already bound
```

### Module State (Module-Level `let` and `@static attr`)

- **Module `let`:** A `let` declared at module level holds state that persists between host calls for the lifetime of the VM. It must have a type annotation (or an inferable initializer) and an initializer that is either a `comptime` expression, an empty collection literal (`[]`, `{}`), or `None`.
- **Initialization:** All module state is initialized when the module is loaded, before any function of the module can run. Because initializers cannot call code, the initialization order between modules (including circular imports) is irrelevant.
- **Visibility:** A module `let` may be `@private` (default) or `@public(get)`: readable from other modules, writable only inside its own module. Plain `@public` is a compile-time error.
- **`@static attr`:** Inside a `class` or `struct`, an `attr` marked `@static` is type-level state accessed as `TypeName.field`. It obeys the same initializer rules as a module `let`, and the same visibility rule: `@private` or `@public(get)`, never plain `@public`. It is stored as module state of the declaring module.
- **No `let` Arguments:** A module `let` or a `@static attr` cannot be passed as a `let` argument (the write-back could overwrite direct writes made by the callee). Copy it into a local first.
- **Access:** Module state is read and written by name from any function of the module, including readonly methods (a readonly `self` does not restrict module state). Closures access it live; it is never captured.
- **Hot Reload:** Module state migrates by name. An added binding is initialized with its initializer, a removed one is discarded, and a binding whose type changed makes the reload fail.

```
// File: scripts/quests/registry.ath (module: quests.registry)
comptime MAX_ACTIVE: int = 8

let active_count: int = 0
let active_by_player: Set[int] = {}
let last_error: Option[str] = None

@public
def try_begin(player_id: int) -> bool:
    if active_count >= MAX_ACTIVE:
        return false
    if not active_by_player.insert(player_id):
        last_error = Some(f"player {player_id} already in a quest")
        return false
    active_count += 1
    return true

@public
def finish(player_id: int):
    if active_by_player.remove(player_id):
        active_count -= 1
```

```
class Goblin(Entity):
    @static
    @public(get)
    attr spawned: int = 0

    @public
    @constructor
    def default(self):
        super.init(40)
        Goblin.spawned += 1

    impl Entity:
        def on_interact(self):
            print("Grr!")
```

### Readonly Views (`const T`)

`const` does **not** freeze objects in the heap: it gives a **deep readonly view** that cannot leak into a mutable one. Every expression of a reference type (`class`, `List`, `Dict`, `Set`, `Cell`, `Weak`, `Task`, function values) or of a value type containing references carries an **access mode**: mutable or readonly.

- **Readonly Sources:** A `const` binding; a parameter without `let`; `self` in a method without `let self`; any expression read through a readonly path (`a.b[i].c` is readonly if `a` is). Readonly-ness is transitive.
- **Implicit Direction Only:** A mutable reference converts implicitly to a readonly view; a readonly view **never** converts back to a mutable reference.
- **Forbidden on a Readonly View:** calling `let self` methods; assigning fields or elements; assigning it to a `let` binding of a non-`const` type; passing it to a `let` parameter; storing it into a field, collection, or closure capture of non-`const` type; returning it from a function with a non-`const` return type.
- **The `const T` Type Qualifier:** Any type can be qualified as readonly. For a pure value type `const T` changes nothing; for a reference type or an impure value type it is a readonly view, obtained without copying. The qualifier is allowed in **return types**, **`attr` types**, **`let` binding annotations**, **function types** (`fn(...) -> const T`), and as the type argument of **`Option`, `Result`, `Weak`, and `Generator`** (`Option[const Npc]`, `Weak[const Npc]`), including as tuple elements inside them. It is not allowed as a type argument of collections or user-defined generics in v1 (`List[const Npc]` is a compile-time error).
- **The `self T` Return Qualifier:** In the return type of an instance method (including inside `Option`, `Result`, `Weak`, or `Generator`), `self T` means "`T` if the method is called through a mutable receiver, `const T` if it is called through a readonly receiver". The method is declared with a readonly `self`, so it is callable in both cases. Its body is checked as if the return type were `const T`, and every returned or yielded value must be **derived from `self`** or newly created in the method. Built-in collections follow the same rule implicitly. A value is derived from `self` if, and only if, it is (closed list):
  1. a path starting at `self`: `self.a`, `self.a.b[i]`, `self.a.get(k)`, including calls of built-in collection methods along the path;
  2. the result of a method returning `self U` called on such a path;
  3. a local variable, loop variable, or pattern binding whose every assignment and initialization (on every path) is itself derived from `self`, or is `None`;
  4. `Some(e)`, `Ok(e)`, or the `if` / `match` expression whose every branch is derived from `self` or `never`.

  Anything else, including the result of a free function or of a method of another object, is not derived from `self`, even if it was computed from `self`, and returning it as `self T` is a compile-time error.

  Three extensions complete the qualifier:
  - **Any Built Type:** `self` may qualify any return type, including a value newly built by the method: `def filter(self, f: fn(self T) -> bool) -> self List[T]` returns a `List[T]` on a mutable receiver and a `const List[T]` on a readonly one. The value must be derived from `self` or newly created, as above.
  - **Callbacks:** In the parameter types of a **function-typed parameter** of an instance method, `self T` means that the callback receives the value with the receiver's access mode: `def find(self, f: fn(self T) -> bool) -> Option[self T]`. Inside the method, such a callback can only be given values derived from `self`.
  - **Tuples:** `self T` and `const T` may be elements of a tuple wherever they are allowed: `Generator[(int, self T)]`, `Option[(self K, self V)]`.

```
@public
def strongest(self) -> Option[self Npc]:
    let best: Option[const Npc] = None             // rule 3: only None and members of self
    for npc in self.members:                       // loop binding: rule 1
        if best.map(fn(b): npc.power > b.power).unwrap_or(true):
            best = Some(npc)                       // rule 4
    return best                                    // valid
```

```
class Grid:
    @private
    attr tiles: Dict[(int, int), Tile]

    @public
    def tile_at(self, x: int, y: int) -> Option[self Tile]:
        return self.tiles.get((x, y))

def repair(let grid: Grid, view: Grid):
    if let tile = grid.tile_at(0, 0):      // mutable receiver: Option[Tile]
        tile.repair()
    if const t = view.tile_at(0, 0):       // readonly receiver: Option[const Tile]
        print(t.durability)
```

- **Weak References from Readonly Views:** `Weak.of(x)` on a readonly `x` produces a `Weak[const T]`, whose `get()` returns `Option[const T]`. A readonly view can therefore never be recovered as a mutable reference through a weak reference.

```
class Bag:
    @private
    attr items: List[int]

    @public
    @constructor
    def empty(self):
        self.items = []

    // Readonly method returning a readonly view: valid
    @public
    def view(self) -> const List[int]:
        return self.items

    // def leak(self) -> List[int]:   // Compile-time error: readonly view escapes
    //     return self.items

    @public
    def items_mut(let self) -> List[int]:
        return self.items

def walk(root: Node):
    // Rebindable variable holding a readonly view (linked-structure traversal)
    let cursor: const Node = root
    while true:
        print(cursor.value)
        cursor = cursor.next else break   // 'break' has type never
```

### Interior Mutability (`Cell[T]`)

`Cell[T]` is a reference type holding one value of any type `T`. Its methods are callable through readonly views, which allows counters and caches inside readonly methods. To keep readonly views sound, a value can be stored into a `Cell` freely, but it never comes out with mutable access when `T` is a reference type or an impure value type.

- `Cell.new(value: T) -> Cell[T]`, `set(self, value: T)`.
- `get(self) -> const T` and `replace(self, value: T) -> const T`. For a pure value type, `const T` is simply `T` (Section 4), so a `Cell[int]` behaves as a plain counter.
- A `Cell[List[(int, int)]]` can therefore cache the last computed path in a readonly method; callers read the cached list as a readonly view.

```
class PathFinder:
    @private
    attr lookups: Cell[int]

    @public
    @constructor
    def create(self):
        self.lookups = Cell.new(0)

    @public
    def find(self, start: (int, int), goal: (int, int)) -> Option[List[(int, int)]]:
        self.lookups.set(self.lookups.get() + 1)   // valid in a readonly method
        return None
```

### Copying Value Types Out of Readonly Paths

- A **pure value type** (primitives, `char`, unit enums, `Range`, and `struct` / `enum` / `Array` / tuple / `Option` / `Result` values containing no reference types, transitively) can always be copied from a readonly path into a `let` binding: the copy is independent.
- An **impure value type** (a value type that transitively contains a reference) can be copied from a readonly path only into a `const` binding or a `const`-qualified location. Copying it into a mutable location requires an explicit deep copy with `.clone()` (`Cloneable`).
- Copies of impure value types are **shallow** in every case (Section 8).

```
struct Loadout:
    @public
    attr slots: List[int]

def equip(src: Loadout):
    const view = src           // Valid: stays readonly
    // let edit = src          // Compile-time error: impure value copied out of a readonly path
    let edit = src.clone()     // Valid: independent deep copy
    edit.slots.push(42)
```

> **Aliasing Note:** A readonly view guarantees that **this path** cannot mutate the object graph. If another `let` binding aliases the same `class`, `List`, `Dict`, or `Set`, mutations through that `let` binding remain visible through the readonly view.

---

## 5. Control Flow

### Booleans and Logical Operators

- **Literals:** `true` and `false`.
- **Strict Conditions:** Conditions in `if`, `elif`, and `while` must evaluate strictly to `bool`.
- **Logical Keywords:** `not`, `and`, `or` (short-circuiting); `not` binds lower than comparisons.

### Conditionals

- **Statement Form:** Python-style `if` / `elif` / `else` blocks.
- **Expression Form:** `if cond: a elif cond2: b else: c` evaluates to a value. All branches are single expressions of the same type (or `never`), and `else` is mandatory. The expression must fit on one logical line, or be wrapped in parentheses (where newlines are ignored). Inside an `if` expression, branch expressions are parsed above the fallback level (16), so an `Option` fallback inside a branch requires parentheses.

```
const dmg = if is_crit: base * 2 else: base

const tier = (
    if score > 90: "S"
    elif score > 70: "A"
    else: "B"
)

const bonus = if has_buff: (lookup("buff") else 0) else: 0
```

### Conditional Bindings (`if const`, `if let`, `while const`, `while let`)

`if const PATTERN = EXPR:` runs its block only if `EXPR` matches the refutable `PATTERN`; the pattern's bindings are scoped to that block. It may be followed by `elif` (including `elif const` and `elif let`) and `else`. `while const PATTERN = EXPR:` re-evaluates `EXPR` before each iteration and stops at the first mismatch.

When `PATTERN` is a bare identifier and `EXPR` has type `Option[T]`, the identifier matches the `Some` payload.

- **`const` form:** the bindings are readonly views, like a `const` binding.
- **`let` form (`if let`, `elif let`, `while let`):** the bindings are mutable, under exactly the rules of `let x = value` (Section 4):
  - a **reference type** payload binds its handle with mutable access, so `pet.heal(10)` modifies the object held by the `Option`. This requires `EXPR` to come from a mutable path; on a readonly path it is a compile-time error;
  - a **pure value type** payload is copied and may always be bound with `let`; modifying or reassigning the binding never changes the matched value;
  - an **impure value type** payload read through a readonly path is a compile-time error (use `.clone()` or the `const` form).
- Bindings of either form follow the no-shadowing rule (Section 4).

```
if const pet = player.pet:                      // Option[Pet], readonly binding
    print(pet.name)

if let pet = hero.pet:                          // mutable binding: 'hero' must be a mutable path
    pet.heal(10)                                // modifies the Pet held by hero.pet

while let job = jobs.pop_front():               // Deque[Job]; Job is a struct (pure value type)
    job.retries += 1                            // modifies the local copy only
    run(job)

if const Effect.Damage(amount = a) = effect:
    print(f"{a} damage")
elif const Effect.Heal(amount = h) = effect:
    print(f"{h} heal")
else:
    pass

while const msg = inbox.pop_front():            // Deque[Message]
    handle(msg)

if const merchant = entity as? Merchant:
    merchant.open_shop()
```

### Loops

- **`while` Loops:** Execute while a strict `bool` condition remains `true`. A `while true:` loop that contains no `break` targeting it is **divergent**: definite-assignment and missing-return analysis treat the code after it as unreachable.
- **Range Loops:** `start..end` (exclusive) and `start..=end` (inclusive) over `int` or `char`. A range literal iterated directly, including through `.rev()` and `.step_by(n)`, is compiled to counter-based bytecode without allocating.
- **Collection and Generator Loops:** `for pattern in value:` iterates over any `Iterable[T]` (`Array`, `Slice`, `List`, `Dict`, `Set`, `Range`, `Generator[T]`, user types implementing `Iterable[T]`).
- **Loop Patterns:** The loop binding is an irrefutable pattern; a top-level tuple pattern may omit its parentheses (`for k, v in dict:`).
- **Loop Variable Scope:** Loop bindings are `const` (readonly) by default and scoped to the loop body; they are not visible after the loop.
- **Mutable Iteration (`for let`):** `for let x in collection:` is allowed when `collection` is a `List`, `Array`, or `Slice` reached through a mutable path; over a `Dict`, `for let k, v in d:` binds the key as a readonly copy and the value as described below. The binding is an **alias of the element's slot**: for a reference type it is a mutable handle; for a value type, every modification of the binding is written to the slot immediately, so the next iteration already sees it. Reassigning the binding replaces the element. Structural changes (push, insert, remove) during the loop still raise `VmTrap::ConcurrentModification`. `for let` over a `Set`, a `Range`, or a generator is a compile-time error.
- **`for let` on User Types:** On a value of a user type reached through a mutable path:
  - if the type implements `IterableMut[T]`, the loop visits slots `0` to `slot_count() - 1` (count read once, before the first iteration). The binding reads `slot_get(i)`, and every modification or reassignment of the binding calls `slot_set(i, value)` immediately. This is the only form that writes value-type elements back;
  - otherwise, if it implements `Iterable[T]` and `T` is a reference type, the binding is the mutable handle produced by `iter()` (its `self T` yields `T` on a mutable receiver);
  - otherwise, `for let` is a compile-time error.

```
class Party:
    @private
    attr members: List[Npc]

    impl Iterable[Npc]:
        def iter(self) -> Generator[self Npc]:
            for npc in self.members:
                yield npc

class Formation:
    @private
    attr slots: List[Vec2]

    impl IterableMut[Vec2]:
        def iter(self) -> Generator[self Vec2]:
            for pos in self.slots:
                yield pos
        def slot_count(self) -> int:
            return self.slots.len()
        def slot_get(self, i: int) -> self Vec2:
            return self.slots[i]
        def slot_set(let self, i: int, value: Vec2):
            self.slots[i] = value

def advance(let party: Party, let formation: Formation):
    for let npc in party:            // reference elements through Iterable
        npc.heal(5)
    for let pos in formation:        // value elements through IterableMut
        pos.translate(0.0, 1.0)      // calls formation.slot_set(i, pos)
```

```
for let npc in npcs:          // List[Npc]
    npc.heal(5)

for let pos in waypoints:     // List[Vec2], a value type
    pos.translate(0.0, 1.0)   // written to waypoints[i] immediately
```
- **Concurrent Modification:** Mutating a `List`, `Dict`, or `Set` (push, pop, insert, remove) while it is being iterated raises `VmTrap::ConcurrentModification` (checked through a per-collection version counter).
- **Loop Control:** `break` and `continue`, both of type `never`.
- **Labels:** A `for` or `while` loop may be prefixed by `label:`. `break label` and `continue label` (the label directly after the keyword) then target that loop from any nested loop. Label names follow identifier rules and the no-shadowing rule.

```
def find_free_tile(grid: Grid, w: int, h: int) -> Option[(int, int)]:
    let found: Option[(int, int)] = None
    rows: for y in 0..h:
        for x in 0..w:
            if not grid.contains_key((x, y)):
                found = Some((x, y))
                break rows
    return found

def scan_zones(start: int, end: int, check_boss: bool):
    let active_zones = 0
    for zone in start..=end:
        if zone == 0 or not is_unlocked(zone):
            continue
        if zone == 10 and check_boss:
            print("Boss arena ready")
        elif zone != 1:
            active_zones += 1
        else:
            print("Starting zone")

    const prices: Dict[str, int] = {"potion": 50, "elixir": 200}
    for name, price in prices:
        print(f"{name}: {price}")
```

### Ranges (`Range[T]`)

`Range[T]` (with `T` = `int` or `char`) is a pure value type produced by `a..b` and `a..=b`. It can be stored, passed, and returned.

| Method | Returns | Notes |
| :--- | :--- | :--- |
| `rev()` | `Range[T]` | Same elements in reverse order |
| `step_by(n: int)` | `Range[T]` | Keeps every `n`-th element starting from the first; `n <= 0` raises `VmTrap::InvalidArgument` |
| `contains(x: T)` | `bool` | |
| `len()` | `int` | |
| `is_empty()` | `bool` | |
| `start()`, `end()` | `T` | Bounds as written |
| `is_inclusive()` | `bool` | |

- **Empty Ranges:** `a..b` with `a >= b` and `a..=b` with `a > b` are empty. `rev()` never turns an empty range into a non-empty one: `(5..2).rev()` is empty; write `(2..5).rev()` to count down from 4 to 2.
- **Slicing:** Only a range that has not been reversed or stepped can index a collection or a string; any other range raises `VmTrap::InvalidArgument`.

```
for i in (0..10).rev():           // 9, 8, ..., 0
    print(i)

for i in (0..=100).step_by(25):   // 0, 25, 50, 75, 100
    print(i)

const visible: Range[int] = 0..32
if visible.contains(tile_x):
    draw(tile_x)
```

---

## 6. Classes and Traits

Object-oriented design combines single class inheritance with multiple `trait` contracts, decorator-based visibility, named constructors, and explicit `self` mutability.

### Modifiers and Member Syntax

Visibility defaults to `@private` when omitted. Each decorator goes on its own line (Section 0).

| Decorator / Keyword | Target | Role |
| :--- | :--- | :--- |
| **`@public`** | `attr`, `def`, `@constructor`, `@static` | Accessible from anywhere |
| **`@public(get)`** | `attr` | Readable from anywhere, writable only within the declaring type |
| **`@protected`** | `attr`, `def`, `@constructor`, `@static` | Accessible within the class and its subclasses (classes only) |
| **`@private`** | `attr`, `def`, `@constructor`, `@static` | Accessible only within the declaring type (default) |
| **`@abstract`** | `class`, `def` | Non-instantiable class, or bodyless method contract |
| **`@final`** | `class`, `def` | Class cannot be inherited; method cannot be overridden |
| **`@constructor`** | `def` | Named constructor called via `ClassName.name(...)` |
| **`@static`** | `def`, `attr` | Type-level method (no `self`) or type-level state (Section 4) |
| **`attr`** | Field declaration | Typed attribute with an optional default value |
| **`impl`** | Type body block | Groups parent overrides and trait implementations |

### Class Header

A class header lists **at most its parent class**: `class Npc(Entity):`. Traits are never listed in the header; they are implemented only through `impl Trait:` blocks, exactly as for `struct` and `enum`.

### Bodyless Declarations

A method declaration without a trailing `:` and body is valid **only** when it is marked `@abstract` (inside an `@abstract` class), marked `@extern`, or declared inside a `trait`. Anywhere else it is a compile-time error, so a forgotten `:` can never silently produce an abstract method.

### Constructors

- **Named Constructors (`@constructor`):** Invoked uniformly as `ClassName.constructor_name(...)`.
- **Parent Initialization:** A subclass constructor must call exactly one parent constructor via `super.<constructor_name>(...)` on every path, before any access to inherited members.
- **Field Defaults:** An `attr` default is an arbitrary expression without access to `self`, evaluated at each construction that does not assign the field (and once per migrated instance during hot reload). Defaults are evaluated in declaration order, before the constructor body.
- **Definite Field Initialization:** Every `attr` without a default value must be assigned on every path through every constructor. Until all fields are initialized, `self` cannot be used other than for field assignment: calling methods on `self`, passing `self` as an argument, storing it, or capturing it in a closure is a compile-time error.
- **Abstract Classes:** A class marked `@abstract` cannot be instantiated directly. Its constructors cannot be `@public`.
- **`self` in Constructors:** `self` is implicitly mutable during initialization.
- **Shared Namespace:** Constructors and `@static` methods and attributes of a type share a single namespace; two members with the same name are a compile-time error. A constructor satisfies a `@static` trait method with the same name, the same parameters, and a `Self` return type (a class with `@constructor def default(self)` implements `Default.default()`).

### Method Mutability (`self` vs. `let self`)

- **Immutable by Default (`self`):** `self` is a readonly view (Section 4); such methods are callable on both `const` and `let` instances.
- **Explicit Mutation (`let self`):** Methods that mutate state declare `let self` and are callable only through mutable paths.

### Inheritance, Virtual Dispatch, and `@final`

- **Single Class Inheritance:** A class inherits from at most one parent class.
- **Virtual by Default:** Every non-`@private`, non-`@static`, non-`@final` method of a class is virtual. `@private` methods are statically dispatched.
- **Overrides Live in `impl Parent:`:** Overriding a concrete or abstract parent method must be written inside an `impl Parent:` block. Redeclaring a parent method name outside of it is a compile-time error.
- **`@final`:** A `@final class` cannot be subclassed. A `@final` method cannot be overridden by subclasses (it can be declared in the class body or inside an `impl` block to seal an override).
- **Calling the Parent Implementation:** Inside an `impl Parent:` block, `super.method(...)` calls the parent class implementation of that method.
- **Type Tests and Downcasts:** `x is T` and `x as? T` (Section 0).

### Traits

- **Pure Contracts:** A `trait` declares method signatures and has no `attr` fields.
- **Default Methods:** A trait method may provide a body; implementers inherit it and may override it inside `impl Trait:`.
- **Static Trait Methods:** A trait may declare `@static` methods. They are callable through a generic type parameter (`T.default()`) or a concrete type (`Rogue.default()`), never through a trait-typed value.
- **Supertraits:** `trait Combatant: Printable + Hashable:` requires every implementer of `Combatant` to also implement `Printable` and `Hashable`. A value of type `Combatant` can call their methods. Cyclic supertrait chains are a compile-time error.
- **Multiple Traits:** A class, struct, or enum can implement any number of traits through `impl Trait:` blocks.
- **Several Implementations of a Generic Trait:** A type may implement the same generic trait several times with different type arguments (`impl From[str]:` and `impl From[IoError]:`). A call is resolved from the static types of its arguments; if two implementations could apply, the call is a compile-time error and must be disambiguated with `as` (`(x as From[str])`).
- **Inheritance of Signatures:** Methods inside an `impl` block inherit the visibility of the declaration they implement. `@static` must be repeated on static implementations.

```
@abstract
class Entity:
    @public
    attr health: int = 100

    @protected
    @constructor
    def init(self, health: int):
        self.health = health

    @public
    @abstract
    def on_interact(self) -> void

    @public
    def describe(self) -> str:
        return f"Entity({self.health})"


trait Tradeable:
    @public
    def open_shop(self) -> void

    // Default method
    @public
    def shop_name(self) -> str:
        return "General Store"


class Npc(Entity):
    @public
    @constructor
    def default(self):
        super.init(100)

    @public
    @constructor
    def with_health(self, health: int = 200):
        super.init(health)

    @public
    def heal(let self, amount: int):
        self.health += amount

    impl Entity:
        def on_interact(self):
            print("Hello, traveler!")

        @final
        def describe(self) -> str:
            return "Npc / " + super.describe()


@final
class Merchant(Entity):
    @public
    @constructor
    def default(self):
        super.init(150)

    impl Entity:
        def on_interact(self):
            self.open_shop()

    impl Tradeable:
        def open_shop(self):
            print(f"Opening {self.shop_name()}...")


def main():
    const guard = Npc.default()
    let companion = Npc.with_health(120)

    companion.heal(30)
    guard.on_interact()
```

### Resolving Method Conflicts (`as`)

If a parent class and a trait (or two traits) declare a method with the same name, an unqualified call is rejected as ambiguous. Disambiguate with `as`, inline or through a typed binding:

```
trait Talkable:
    @public
    def activate(self) -> void

trait Vendor:
    @public
    def activate(self) -> void

@final
class Innkeeper(Entity):
    @public
    @constructor
    def default(self):
        super.init(120)

    impl Entity:
        def on_interact(self):
            (self as Talkable).activate()

    impl Talkable:
        def activate(self):
            print("Dialogue triggered")

    impl Vendor:
        def activate(self):
            print("Shop UI triggered")

    @public
    def activate_both(self):
        (self as Talkable).activate()
        (self as Vendor).activate()

def main():
    const keeper = Innkeeper.default()
    (keeper as Vendor).activate()
    const vendor: Vendor = keeper
    vendor.activate()
```

### Static Methods (`@static`)

- **Explicit `@static` Required:** A method that omits `self` / `let self` without `@static` is a compile-time error.
- **No `self` Allowed** on `@static` methods.
- **Type-Only Invocation:** Calling a `@static` method on an instance is a compile-time error.
- **Allowed in Traits** (see above), subject to object safety (Section 11).

### Default Parameters and Named Arguments

- **Default Parameter Values:** Allowed on trailing parameters only. A default is an arbitrary expression, evaluated **at each call that omits the argument**, after all explicitly passed arguments have been bound, from left to right in parameter order. It is evaluated in the scope of the declaring module and may reference earlier parameters (as readonly views).
- **Defaults Belong to the Original Declaration:** A method implemented in an `impl Parent:` or `impl Trait:` block cannot redeclare the default values of the declaration it implements; it inherits them. A call uses the defaults of the **static** type of the receiver.
- **Function Values Have No Defaults:** A function converted to a `fn` value loses its default values and parameter names; every argument must be passed positionally.
- **Named Arguments:** `spawn_npc("Goblin", hostile = true)`. Positional arguments cannot follow named ones, passing a parameter twice is an error, and all required parameters must be supplied.
- **Evaluation Order:** Explicit arguments are evaluated strictly left-to-right in call-site order, then defaults.
- **Parameter Name Preservation (`impl`):** Methods in `impl Parent:` / `impl Trait:` blocks must keep the exact parameter names of the declaration they implement.

```
trait Attacker:
    @public
    def strike(self, target_id: int, critical: bool = false) -> int

class Rogue:
    @public
    @constructor
    def create(self):
        pass

    @public
    @static
    def base_damage() -> int:
        return 25

    impl Attacker:
        def strike(self, target_id: int, critical: bool = false) -> int:
            return if critical: Rogue.base_damage() * 2 else: Rogue.base_damage()

def teleport(let hero: Npc, to: Vec2 = Vec2.new(0.0, 0.0), delay: float = 0.0):
    pass

def spawn_wave(count: int, spacing: float = 64.0 / (count as float)):
    pass

def main():
    const rogue = Rogue.create()
    const dmg = rogue.strike(critical = true, target_id = 42)
    print(dmg)
```

---

## 7. Collections, Tuples, Strings, and Option

### Collection Types

| Type | Semantics | Literal Syntax | Notes |
| :--- | :--- | :--- | :--- |
| **`Array[T, N]`** | Fixed-size value collection | `[a, b, c]` | `N` is an integer literal or `comptime` constant; copied on assignment |
| **`Slice[T]`** | Non-escaping view `{ target, start, len }` | `col[a..b]` / `col[a..=b]` | Borrows a range of an `Array` or `List` |
| **`List[T]`** | Dynamically resizable reference collection | `[]`, `[a, b]` | Shared identity on assignment |
| **`Dict[K, V]`** | Key-value reference map (insertion order) | `{}`, `{k: v}` | `K: Hashable` |
| **`Set[T]`** | Reference set (insertion order) | `{}`, `{a, b}` | `T: Hashable` |
| **Tuple `(A, B, ...)`** | Fixed heterogeneous value aggregate | `(1, "a")`, `(x,)` | Fields `.0`, `.1`, ...; value semantics |

`Deque[T]` (double-ended queue) and `Heap[T]` (binary min-heap, `T: Comparable`) are provided by `std.collections`.

### Collection Rules

- **Contextual Typing of Literals:** Every `[...]` and `{...}` literal is typed from its **expected type**: an annotated binding, the type of the field or place being assigned, a parameter type, the function's return type, the element type of an enclosing typed literal, or a default value's parameter type. A literal with no expected type is a compile-time error. Tuple literals are inferred. `{}` is an empty `Dict` or `Set` depending on the expected type. In a non-empty `{...}` literal, the **first element** decides its form: `{k: v, ...}` is a `Dict` literal and `{a, ...}` a `Set` literal; every later element must have the same form, and the form must agree with the expected type.
- **Explicit Array Size:** `Array[T, N]` always requires `N`; a mismatch with the literal is a compile-time error.
- **Large Arrays:** `Array.filled(value: T)` repeats a value; `Array.from_fn(f: fn(int) -> T)` calls `f` with each index from `0` to `N - 1`. `N` comes from the expected type.
- **Hashable Keys:** `Dict` keys and `Set` elements must implement `Hashable`. This includes `int`, `bool`, `char`, `str`, tuples, enums and structs whose fields are all hashable, and classes (by identity, unless overridden). `float` is not `Hashable`, and neither is any type containing one.
- **Readonly Collections:** A readonly view forbids element writes, resizing, and key insertion/removal.
- **Direct Indexing vs. Safe Access:** `col[i]` / `dict[key]` trap on invalid reads (`VmTrap::IndexOutOfBounds`, `VmTrap::MissingKey`); `.get(i)` / `.get(key)` return `Option` and never trap.
- **Dictionary Assignment:** `dict[key] = value` inserts the key if it is absent and replaces the value otherwise. A compound assignment (`dict[key] += 1`) on an absent key raises `VmTrap::MissingKey`.
- **Iteration:** `Array`, `Slice`, and `List` yield elements; `Dict` yields `(K, V)` tuples and `Set` yields elements, both in insertion order.

```
comptime HOTBAR_SIZE: int = 3
comptime CHUNK: int = 16

def sum_scores(scores: Slice[int]) -> int:
    let total = 0
    for score in scores:
        total += score
    return total

def empty_inventory() -> List[int]:
    return []                                   // typed by the return type

def main():
    const hotbar: Array[int, HOTBAR_SIZE] = [101, 204, 309]
    const heights: Array[int, CHUNK] = Array.from_fn(fn(i): i * 2)
    const blank: Array[bool, 256] = Array.filled(false)

    let inventory: List[int] = []
    inventory.push(500)

    const total = sum_scores(hotbar[0..2])
    print(sum_scores([1, 2, 3]))                 // typed by the parameter

    let tiles: Dict[(int, int), str] = {}
    tiles[(0, -1)] = "grass"                    // inserts
    const pos = (0, -1)
    const (x, y) = pos
    print(f"{x},{y} -> {tiles[pos]}")

    let seen: Set[int] = {}
    _ = seen.insert(42)
    print(total)
```

### Collection Reference

`n` is the length of the receiver, `m` the length of the argument. Methods that modify the receiver require a mutable path.

#### `List[T]`

| Method | Returns | Complexity | On failure |
| :--- | :--- | :--- | :--- |
| `List.with_capacity(n)` | `List[T]` | O(1) | `n < 0`: `VmTrap::InvalidArgument` |
| `len()`, `is_empty()` | `int`, `bool` | O(1) | — |
| `[i]` (read / write) | `T` | O(1) | `VmTrap::IndexOutOfBounds` |
| `get(i)` | `Option[T]` | O(1) | `None` |
| `first()`, `last()` | `Option[T]` | O(1) | `None` if empty |
| `push(x)` | `void` | O(1) amortized | — |
| `pop()` | `Option[T]` | O(1) | `None` if empty |
| `insert(i, x)` | `void` | O(n) | `i > len`: `VmTrap::IndexOutOfBounds` |
| `remove(i)` | `T` | O(n) | `VmTrap::IndexOutOfBounds` |
| `extend(other: Slice[T])` | `void` | O(m) | — |
| `clear()` | `void` | O(n) | — |
| `contains(x)` | `bool` | O(n) | — |
| `index_of(x)` | `Option[int]` | O(n) | `None` |
| `find(f: fn(T) -> bool)` | `Option[T]` | O(n) | `None` |
| `any(f)`, `all(f)` | `bool` | O(n), short-circuit | — |
| `filter(f: fn(T) -> bool)` | `List[T]` | O(n), eager | — |
| `map(f: fn(T) -> U)` | `List[U]` | O(n), eager | — |
| `min()`, `max()` | `Option[T]` | O(n), `T: Comparable` | `None` if empty |
| `sort()` | `void` | O(n log n), stable, `T: Comparable` | — |
| `sort_by(f: fn(T, T) -> Ordering)` | `void` | O(n log n), stable | — |
| `reverse()` | `void` | O(n) | — |
| `join(sep: str)` | `str` | O(total length), `T = str` only | — |
| `iter()`, `enumerate()` | `Generator[T]`, `Generator[(int, T)]` | O(1) to create | — |
| `zip(other: Slice[U])` | `Generator[(T, U)]` | O(1) to create; stops at the shorter | — |

#### `Dict[K, V]`

| Method | Returns | Complexity | On failure |
| :--- | :--- | :--- | :--- |
| `len()`, `is_empty()` | `int`, `bool` | O(1) | — |
| `[k]` (read) | `V` | O(1) average | `VmTrap::MissingKey` |
| `[k] = v` | statement | O(1) average | — |
| `get(k)` | `Option[V]` | O(1) average | `None` |
| `insert(k, v)` | `Option[V]` (previous value) | O(1) average | — |
| `remove(k)` | `Option[V]` | O(1) amortized; insertion order of the other keys is preserved | `None` |
| `contains_key(k)` | `bool` | O(1) average | — |
| `clear()` | `void` | O(n) | — |
| `keys()`, `values()`, `items()` | `Generator[K]`, `Generator[V]`, `Generator[(K, V)]` | O(1) to create | — |

#### `Set[T]`

| Method | Returns | Complexity | On failure |
| :--- | :--- | :--- | :--- |
| `len()`, `is_empty()` | `int`, `bool` | O(1) | — |
| `insert(x)` | `bool` (`true` if newly inserted) | O(1) average | — |
| `remove(x)` | `bool` (`true` if it was present) | O(1) amortized | — |
| `contains(x)` | `bool` | O(1) average | — |
| `clear()` | `void` | O(n) | — |
| `union(other)`, `intersection(other)`, `difference(other)` | `Set[T]` (new) | O(n + m) | — |
| `is_subset(other)` | `bool` | O(n) | — |
| `iter()` | `Generator[T]` | O(1) to create | — |

#### `Array[T, N]` and `Slice[T]`

| Method | Returns | Complexity | On failure |
| :--- | :--- | :--- | :--- |
| `Array.filled(v)`, `Array.from_fn(f)` | `Array[T, N]` | O(N) | — |
| `len()` | `int` | O(1) | — |
| `[i]` (read / write) | `T` | O(1) | `VmTrap::IndexOutOfBounds` |
| `get(i)` | `Option[T]` | O(1) | `None` |
| `[a..b]`, `[a..=b]` | `Slice[T]` | O(1) | `VmTrap::IndexOutOfBounds` |
| `contains(x)`, `index_of(x)`, `find(f)`, `any(f)`, `all(f)`, `min()`, `max()` | as for `List` | O(n) | as for `List` |
| `sort()`, `sort_by(f)`, `reverse()` | `void` | as for `List` | — |
| `iter()`, `enumerate()` | generators | O(1) to create | — |
| `to_list()` | `List[T]` | O(n) | — |

Slice element access additionally raises `VmTrap::SliceInvalidated` if the underlying `List` has shrunk below `start + len`.

### Slices Are Non-Escaping

`Slice[T]` is a second-class view whose lifetime is bounded by the frame that created it:

- A slice may be a local binding or a parameter. It **cannot** be returned, stored in a field, a collection, or a tuple stored elsewhere, captured by a closure, passed to `spawn`, or passed across the `@extern` boundary.
- **Mutability:** A slice taken through a mutable path is mutable (`s[i] = x` writes into the underlying collection). A slice taken through a readonly path is readonly.
- **Invalidation:** A slice over a `List` re-validates its range on every access; if the list has shrunk below `start + len`, access raises `VmTrap::SliceInvalidated`.
- **Escaping a Slice:** `.to_list()` copies its contents into a new `List[T]`.
- **Implicit Conversion:** A `List[T]` or `Array[T, N]` passed as a call argument where a `Slice[T]` is expected converts to a slice of the whole collection, keeping its access mode. A collection literal whose expected type is `Slice[T]` creates a temporary `List[T]` that lives for the duration of the call: `sum_scores([1, 2, 3])` is valid.

### Strings (`str`) and Characters (`char`)

- `str` is immutable UTF-8. `len()` returns the **byte** length in O(1); `char_count()` returns the number of Unicode scalars in O(n).
- **No Direct Indexing:** `s[i]` is a compile-time error. Use `s.chars()` (`Generator[char]`), `s.byte_at(i) -> Option[int]`, or byte-range slicing `s[a..b]`, which returns a new `str` and raises `VmTrap::InvalidUtf8Boundary` if a bound splits a character.
- **Methods:** `contains`, `starts_with`, `ends_with`, `find -> Option[int]`, `split(sep) -> List[str]`, `lines -> List[str]`, `trim`, `trim_start`, `trim_end`, `to_upper`, `to_lower`, `replace(from_text, to_text)`, `repeat(n)`, `parse_int -> Result[int, str]`, `parse_float -> Result[float, str]`. Complexity is O(n) in the length of the string for all of them.
- **Efficient Building:** `List[str].join(sep)` and `std.text.StringBuilder` avoid quadratic `+=` loops.
- **`char` Methods:** `is_alphabetic`, `is_numeric`, `is_whitespace`, `to_upper`, `to_lower`, `to_str`, `offset(n) -> Option[char]`, `char.from_int(n) -> Option[char]`.

### Nullability and `Option[T]`

No type is nullable; absence is modeled with `Option[T]`.

- **Constructors:** `Some(value)` / `None`.
- **Discriminants:** `Option` is declared with `None = 0` and `Some = 1`, and `Result` with `Ok = 0` and `Err = 1` (`stdlib/prelude.ath`). They are visible through reflection and `std.json`.
- **Propagation (`try`):** Inside an `Option`-returning function, `try` unwraps `Some` or returns `None` early.
- **Flat Consumption (`else`):** `expr else fallback` or `expr else:` with the same Block Divergence Rule as `catch:`.
- **Conditional Binding:** `if const x = opt:` / `if let x = opt:` (Section 5).

```
def find_price(prices: Dict[str, int], name: str) -> Option[int]:
    return prices.get(name)

def find_discounted_price(prices: Dict[str, int]) -> Option[int]:
    const base = try find_price(prices, "elixir")
    return Some(base / 2)

def main():
    const prices: Dict[str, int] = {"potion": 50, "elixir": 200}
    const potion_cost = find_price(prices, "potion") else 10
    const relic_cost = find_price(prices, "relic") else:
        print("Item not available")
        return
    print(potion_cost)
    print(relic_cost)
```

---

## 8. Value vs. Reference Semantics, Parameters, and VM Memory

Memory management is fully automatic: scripts have no raw pointers and cannot corrupt memory.

### Value vs. Reference Semantics

| Category | Types | Assignment (`b = a`) |
| :--- | :--- | :--- |
| **Value Types** | Primitives, `char`, `struct`, `enum`, `Array[T, N]`, tuples, `Range[T]`, `Option[T]`, `Result[T, E]` | Copies the value |
| **Non-Owning Views** | `Slice[T]` | Copies the view descriptor (non-escaping) |
| **Reference Types** | `class`, `List[T]`, `Dict[K, V]`, `Set[T]`, `Cell[T]`, `Weak[T]`, `Task[T]`, `Generator[T]`, function values | Copies the handle (shared identity) |

- **Trait-Typed Values:** A variable of trait type takes the semantics of its dynamic value: a `class` instance is shared by handle; a `struct` or `enum` value is copied (boxed transparently, copy-on-write).
- **Shallow Copies:** Copying a value type copies its own fields. A field of reference type is copied as a handle, so after `let b = a` on a `struct` containing a `List`, `a` and `b` share that `List`. An independent copy requires `.clone()`. The compiler emits a **warning** when an impure value is copied from one `let` binding into another `let` binding.
- **Copy Implementation Freedom:** The VM stores composite values (`struct`, `enum` payloads, `Array`, tuples) as heap records with a **share count** and clones them lazily on the first write when shared (copy-on-write). Copying a value is therefore O(1). The share count is used only for copy-on-write, never for reclamation.

```
struct Party:
    @public
    attr name: str
    @public
    attr members: List[int]

def main():
    let a = Party(name = "Red", members = [1, 2])
    let b = a                      // warning: impure value copied; 'members' is shared
    b.name = "Blue"                // a.name is still "Red"
    b.members.push(3)              // a.members is now [1, 2, 3]
    let c = a.clone()              // fully independent
```

### Value Types (`struct`)

- **Supported Features:** `@public` / `@public(get)` / `@private`, `attr`, `@static attr`, `@constructor`, `@static`, `def` (`self` / `let self`), `impl Trait:` blocks.
- **Restrictions:** No inheritance, no `@abstract`, no `@protected`, no `@final` (structs are implicitly final, so their methods are never virtual).
- **Memberwise Constructor:** Every struct gets a generated constructor called with the type name and **named arguments only**: `ItemKey(id = 3, tag = "sword")`, in addition to its named `@constructor` methods (`Vec2.new(1.0, 2.0)` and `Vec2(x = 1.0, y = 2.0)` coexist). Fields with a default value are optional. The generated constructor is accessible only where every field is accessible for construction: a struct with a `@private` or `@protected` field can only be built this way from inside its own methods. A `@public(get)` field does not restrict it, since setting an initial value does not modify an existing object.
- **`@no_memberwise`:** A struct marked `@no_memberwise` gets no memberwise constructor, which lets a named constructor guarantee an invariant (a vector that is always normalized). Such a struct must declare at least one `@constructor`; otherwise it is a compile-time error. A `@no_memberwise` struct cannot be built in a `comptime` expression.

```
@no_memberwise
struct Direction:
    @private
    attr x: float
    @private
    attr y: float

    @public
    @constructor
    def towards(self, dx: float, dy: float):
        const len = (dx * dx + dy * dy).sqrt()
        self.x = dx / len
        self.y = dy / len
```

```
struct Vec2:
    @public
    attr x: float = 0.0
    @public
    attr y: float = 0.0

    @public
    @constructor
    def new(self, x: float, y: float):
        self.x = x
        self.y = y

    @public
    def translate(let self, dx: float, dy: float):
        self.x += dx
        self.y += dy

struct ItemKey:
    @public
    attr id: int
    @public
    attr tag: str = ""

def main():
    let waypoints: Array[Vec2, 2] = [Vec2.new(0.0, 0.0), Vec2.new(3.0, 4.0)]
    let shifted = waypoints[0]
    shifted.translate(1.0, 2.0)
    print(waypoints[0].x)  // 0.0
    print(shifted.x)       // 1.0

    const sword = ItemKey(id = 3, tag = "sword")
    const unnamed = ItemKey(id = 4)
```

### Arithmetic Traits (`Add`, `Sub`, `Mul`, `Div`, `Neg`)

- `a + b`, `a - b`, `a * b`, `a / b` call `a.add(b)`, `a.sub(b)`, `a.mul(b)`, `a.div(b)` when the static type of `a` implements `Add[R, O]` (etc.) with `R` the static type of `b`; the expression has type `O`. `-a` calls `a.neg()`, which returns `Self`.
- `struct`, `enum`, and `class` types may implement them. Primitive operators remain built-in and cannot be redefined.
- **Classes:** An operator on class instances is an ordinary method call. By convention it returns a **new** object and leaves its operands unchanged. In-place modification is the job of compound assignment and its own traits (below).

```
class Money:
    @public(get)
    attr cents: int = 0

    @public
    @constructor
    def of(self, cents: int):
        self.cents = cents

    impl Add[Money, Money]:
        def add(self, rhs: Money) -> Money:
            return Money.of(self.cents + rhs.cents)

    impl Mul[int, Money]:
        def mul(self, rhs: int) -> Money:
            return Money.of(self.cents * rhs)

    impl AddAssign[Money]:
        def add_assign(let self, rhs: Money):
            self.cents += rhs.cents

let wallet = Money.of(500)
const shared = wallet
wallet += Money.of(250) * 2      // in place: wallet and shared both hold 1000
const total = wallet + Money.of(1)   // a new object; wallet is unchanged
```
- A type may implement the same trait for several right-hand types (`impl Mul[float, V2]` and `impl Mul[V2, float]` for a dot product); the static type of the right operand selects the implementation. Two implementations with the same `R` are a compile-time error.
- There is no implicit commutativity: `v * 2.0` requires `Mul[float, V2]` on `V2`; `2.0 * v` is a compile-time error because `float` cannot implement traits.
- **Compound Assignment Traits:** `trait AddAssign[R]: def add_assign(let self, rhs: R)`, and likewise `SubAssign[R]` (`sub_assign`), `MulAssign[R]` (`mul_assign`), `DivAssign[R]` (`div_assign`). `a += b` calls `a.add_assign(b)`; the target must be a mutable place, as for any `let self` call. Without the matching trait, `a += b` is a compile-time error, even when `Add` is implemented: compound assignment never silently means `a = a + b`. Write `a = a + b` to rebind explicitly.

```
struct V2:
    @public
    attr x: float = 0.0
    @public
    attr y: float = 0.0

    impl Add[V2, V2]:
        def add(self, rhs: V2) -> V2:
            return V2(x = self.x + rhs.x, y = self.y + rhs.y)

    impl Mul[float, V2]:
        def mul(self, rhs: float) -> V2:
            return V2(x = self.x * rhs, y = self.y * rhs)

    impl Neg:
        def neg(self) -> Self:
            return V2(x = -self.x, y = -self.y)

    impl Mul[V2, float]:                       // dot product
        def mul(self, rhs: V2) -> float:
            return self.x * rhs.x + self.y * rhs.y

    impl AddAssign[V2]:
        def add_assign(let self, rhs: V2):
            self.x += rhs.x
            self.y += rhs.y

def integrate(let pos: V2, vel: V2, dt: float):
    pos += vel * dt                            // AddAssign[V2]
```

### Parameter Passing (`param` vs. `let param`)

- **Readonly by Default (`param: Type`):** The callee receives a readonly view (Section 4) for the duration of the call.
- **`inout` Parameters (`let param: Type`) in Synchronous Functions:** The callee receives the caller's **place** (a mutable location: `let` local, module `let`, field reached through a mutable path, collection slot reached through a mutable path) with uniform **copy-in / copy-out** semantics for every type:
  1. The caller evaluates the place **once** before the call.
  2. The current slot value is copied into the parameter on entry. For reference types, the slot value is the handle, so mutations of the object are visible immediately through every alias.
  3. On normal return (including early `return` or `try` propagation), the final parameter value is written back to the place, left-to-right across `let` parameters. A **reassignment** of a reference-typed `let` parameter (`npc = Npc.default()`) is therefore visible to the caller after the call.
  4. If execution halts with a `VmTrap`, no write-back occurs.
- **`let` Parameters in `async` Functions:** Allowed **only for reference types**, and such a parameter **cannot be reassigned**. It is a mutable handle: mutations are visible immediately and nothing is written back. A `let` parameter of a value type in an `async def` is a compile-time error. This prevents writes performed by other tasks during a suspension from being silently overwritten. Consequently, `async def m(let self)` is valid only in a **class**; on a struct or enum, `let self` is a value-type `let` parameter and is rejected. A state machine that advances asynchronously is written as a class.
- **Call-Site Marker:** Every argument bound to a `let` parameter must be prefixed with `let` at the call site (`apply_buff(let hero, ...)`). Omitting it, or using it on a readonly parameter, is a compile-time error. Method receivers of `let self` methods are exempt from the marker (the receiver path must simply be mutable).
- **Exclusivity:** Two `let` arguments of the same call cannot denote overlapping places. The receiver of a `let self` method counts as a `let` argument. Statically overlapping places (`f(let a, let a)`, `f(let p, let p.pos)`, `hero.move_to(let hero.pos)`) are a compile-time error. Places differing only by dynamic indices (`f(let xs[i], let xs[j])`) are checked before the call and raise `VmTrap::ExclusivityViolation` if they overlap. A place passed as `let` cannot also be passed as a readonly argument of the same call.

```
def inspect(npc: Npc, pos: Vec2):
    // npc.heal(10)            // Compile-time error: 'npc' is readonly
    print(npc.health)
    print(pos.x)

def apply_buff(let npc: Npc, let pos: Vec2, let charges: int):
    npc.heal(25)
    pos.translate(10.0, 5.0)
    charges -= 1

def main():
    const static_npc = Npc.default()
    let hero = Npc.default()
    let position = Vec2.new(0.0, 0.0)
    let charges = 3

    // apply_buff(let static_npc, let position, let charges)  // Compile-time error: 'static_npc' is const
    // apply_buff(hero, position, charges)                    // Compile-time error: missing 'let' markers
    apply_buff(let hero, let position, let charges)
    print(charges)                                            // 2
```

### Readonly-Write Fields (`@public(get)`)

An `attr` marked `@public(get)` is readable from anywhere and writable only from methods of the declaring type. There is no write-only counterpart.

```
class Player:
    @public(get)
    attr health: int = 100

    @public
    def take_damage(let self, amount: int):
        self.health = (self.health - amount).max(0)

// player.health = 999      // Compile-time error outside Player
```

### Equality (`==`, `!=`) and Hashing

`!=` is always `not (a == b)`.

- **Primitives:** Compared by value. `float` follows IEEE 754 (`NaN != NaN`).
- **Value Composites:** Compared structurally by default; overridable through `Equatable` on `struct` and `enum`.
- **Reference Collections:** Compared by content (`List` / `Slice` element-wise in order; `Dict` same key set and equal values regardless of order; `Set` same elements regardless of order).
- **Classes, `Cell`, and Function Values:** Compared by reference identity by default; classes can override through `Equatable`.
- **Consistency Rule:** A type that overrides `Equatable` must also implement `Hashable` explicitly (compile-time error otherwise), so that `a == b` implies `a.hash() == b.hash()`. Mutating the hashed fields of an object while it is used as a `Dict` key or `Set` element is a logic error (lookups may miss), never a memory-safety issue.

```
struct ItemKey:
    @public
    attr id: int
    @public
    attr tag: str = ""

    impl Equatable:
        def equals(self, other: Self) -> bool:
            return self.id == other.id

    impl Hashable:
        def hash(self) -> int:
            return self.id.hash()
```

### Hash Algorithm (Normative)

`hash()` is visible to scripts, so every implementation computes the same value for the same content and seed:

- **Function:** SipHash-1-3 (one compression round, three finalization rounds) with a 128-bit key `(k0, k1)`, where `k0` and `k1` are the first two outputs of SplitMix64 seeded with `VmConfig::hash_seed` (the generator of `std.random`). The 64-bit result is reinterpreted as a two's-complement `int`.
- **Input:** one SipHash state receives the **canonical encoding** of the whole value, built recursively:

| Type | Encoding |
| :--- | :--- |
| `int` | 8 bytes, little-endian |
| `bool` | 1 byte: `0` or `1` |
| `char` | 4 bytes, little-endian Unicode scalar value |
| `str` | Byte length as 8 bytes little-endian, then the UTF-8 bytes |
| Tuple | Each element, in order |
| `struct` | Each field, in declaration order |
| `enum` | The discriminant as 8 bytes little-endian, then each payload field in order |
| `class` (identity) | Its **identity number** as 8 bytes little-endian |
| Type with its own `impl Hashable` | The `int` returned by its `hash()`, as 8 bytes little-endian |

- **Identity Numbers:** Every class instance receives, at allocation, an identity number: `1` for the first object allocated by the VM, then increasing, never reused. It is the value of `ReflectObject.identity()`. Because it depends only on the order of allocations, identity hashes are deterministic, whatever the GC does.
- `Dict` and `Set` use the same function to place keys. Their internal layout is never observable: iteration follows insertion order.
- Values of other types (`float`, collections, `Cell`, functions) are not `Hashable`.

### Garbage Collection

- **Algorithm:** Non-moving, incremental, tri-color **mark & sweep** over the VM heap (`slotmap` arena with generational keys). A Dijkstra write barrier is applied on every field, element, capture, and module-state store.
- **Roots:** All frames of all task stacks (running and suspended), active generators, the host root table, and per-module runtime state (module `let`, `@static attr`, `@extern const` values).
- **Triggering:** Automatically when the bytes allocated since the last cycle exceed a configurable threshold, plus explicit host control (`vm.gc_step(budget)` at the end of a game tick, `vm.collect()` for a full cycle).
- **No Finalizers:** Scripts cannot observe reclamation. GC timing therefore never affects script behavior.
- **Weak References:** `Weak[T]` (for `class` types) does not keep its target alive. `Weak.of(obj)` creates one (a `Weak[const T]` if `obj` is readonly, Section 4); `w.get() -> Option[T]` returns `None` once the target is collected. Useful for parent back-pointers and caches.

### VM Memory and Strings

- **Memory Cap:** Each VM instance has a configurable heap limit in **estimated bytes** (every heap object reports its size). If an allocation would exceed the limit after a full collection, the VM raises `VmTrap::OutOfMemory`.
- **Call Depth Cap:** Each task has a configurable maximum frame depth; exceeding it raises `VmTrap::StackOverflow`.
- **Strings:** String literals live in the constant pool (zero runtime allocation); runtime-constructed strings live on the VM heap.

---

## 9. Enums and Pattern Matching

### Enum Declarations

- **Value Semantics:** Enums are value types copied on assignment.
- **Unit and Payload Variants:** Variants can be simple tags or carry named, typed fields.
- **Discriminants (Every Enum):** **Every variant of every enum declares an explicit discriminant**, payload variants included: `Locked = 10`, `Damage(amount: int) = 10`. Discriminants are `comptime` `int` expressions (`10`, `-1`, `BASE + 1`) and must be unique within the enum. They give each variant a stable identity used by serialization (`std.json`) and reflection, independent of the variant's name. Built-in `Option` and `Result` are exempt.
- **Discriminant API:** For unit-only enums, `x as int` returns the discriminant, `E.from_int(n) -> Option[E]` converts back, and `E.variants() -> List[E]` lists the variants in declaration order. For enums with payloads, the discriminant is read with `x.discriminant() -> int`; `from_int` and `variants()` do not exist.
- **Variant Names:** A variant cannot use a prelude name (`None`, `Some`, `Ok`, `Err`, `Option`, ...).
- **Methods and Traits:** Enums support `@static` methods, `def` methods, and `impl Trait:` blocks, but no inheritance or `@abstract`.
- **Construction:** Variants are always qualified. Payload fields may be passed positionally or by name, with the same rules as function arguments: `Effect.Damage(45)` or `Effect.Damage(amount = 45)`.
- **No Direct Field Access:** `e.amount` is a compile-time error, even if every variant declares a field with that name. Payload fields are read only through patterns (`match`, `if const`).

> **Documentation Guideline:** For an enum whose discriminants are persisted (save files, network protocol, database), space the discriminants by 10 (`10, 20, 30`). New variants can then be inserted later without renumbering existing data.

### Patterns

| Pattern | Example | Matches |
| :--- | :--- | :--- |
| Wildcard | `_` | Anything, binds nothing |
| Binding | `amt` | Anything, binds it (implicitly `const`) |
| Literal | `0`, `"boss"`, `'a'`, `true` | Equal primitive values |
| Range | `1..=5`, `'a'..='z'` | `int` / `char` within the range |
| Variant (positional) | `Effect.Damage(amt)`, `Some(x)`, `None`, `Ok(v)`, `Err(e)` | Enum variants, destructuring payloads in order |
| Variant (named) | `Effect.Teleport(x = tx, ..)` | Enum variants, destructuring the named fields; `..` ignores the others |
| Tuple | `(0, y)` | Tuples element-wise |
| Or-Pattern | `Effect.Heal(n) \| Effect.Damage(n)` | Any alternative; every alternative must bind the same names with the same types |
| Guard | `Effect.Damage(n) if n > 100` | Pattern plus a `bool` condition |

- Patterns nest arbitrarily (`Some(Effect.Damage(n))`, `(Some(a), _)`).
- A named variant pattern without `..` must name every field.
- **Bare Identifiers Always Bind.** A binding pattern whose name matches a visible `comptime` constant is a compile-time error (to prevent accidental catch-all arms). Compare against constants with a guard (`n if n == MAX_LEVEL`).

### Exhaustive `match`

- **Compile-Time Exhaustiveness:** All possible values must be covered. Guarded arms do not count toward exhaustiveness. Missing coverage is a compile-time error; unreachable arms are a compile-time warning.
- **Mandatory `_` on `str`, `int`, and `float`:** A `match` whose subject is of type `str`, `int`, or `float` must end with a `_` arm, even when range arms already cover every value. That `_` arm is exempt from the unreachable-arm warning.
- **Statement Form:** Each arm is `pattern:` followed by an indented block.
- **Expression Form:** When `match` is the complete right-hand side of a binding, assignment, or `return`, each arm is `pattern: expression` on a single line, and all arms must have the same type (or `never`).

```
enum QuestState:
    Locked = 10
    Active = 20
    Completed = 30

enum Effect:
    Damage(amount: int) = 10
    Heal(amount: int) = 20
    Stun(turns: int) = 30
    Teleport(x: int, y: int, instant: bool) = 40
    Nothing = 50

    @public
    def describe(self) -> str:
        match self:
            Effect.Damage(amt) if amt >= 100:
                return f"Deals massive {amt} damage"
            Effect.Damage(amount = amt):
                return f"Deals {amt} damage"
            Effect.Heal(amt):
                return f"Restores {amt} health"
            Effect.Stun(turns):
                return f"Stuns target for {turns} turns"
            Effect.Teleport(x = tx, y = ty, ..):
                return f"Teleports to {tx},{ty}"
            Effect.Nothing:
                return "No effect"

def status_label(state: QuestState) -> str:
    return match state:
        QuestState.Completed: "DONE"
        QuestState.Locked | QuestState.Active: "PENDING"

def grade(score: int) -> char:
    const g = match score:
        90..=100: 'S'
        70..=89: 'A'
        _: 'B'
    return g

def decode_state(code: int) -> Result[QuestState, Error]:
    return match QuestState.from_int(code):
        Some(state): Ok(state)
        None: Err(f"unknown quest state {code}")
```

---

## 10. Modules and Imports

Code organization follows a strict **one file = one module** model.

### Module Paths

- **File-Based Resolution:** A module's import path maps to its file path relative to the project root declared in `athena.toml` (`scripts/engine/math.ath` is imported as `engine.math`).
- **No Boilerplate Header:** Files do not declare a `namespace`.
- **Module-Level Declarations:** Only `import` / `from` statements, `def`, `async def`, `class`, `struct`, `enum`, `trait`, `type` aliases, `comptime` constants, module `let` state (Section 4), and `@extern` declarations (`@extern def`, `@extern class`, `@extern const`) are allowed at the top level. No top-level imperative code and no top-level `const`.

### Module-Level Visibility

| Decorator | Scope |
| :--- | :--- |
| **`@public`** | Exported; importable from other modules or callable from the host runtime |
| **`@private`** | Accessible only within the declaring file (default) |

- **Private Types in Public Signatures:** A public declaration (a `@public` function, a public method, the type of a public `attr`, a public `type` alias) cannot mention a private type in its parameters, return type, or field type. This is a compile-time error. Values are not restricted: a public function may return the value of a private `comptime` constant or a private function as a function value, since their types are public.

### Imports and Re-exports

- **Explicit Only:** Wildcard imports are forbidden. Every module, including the standard library, must be imported before use: `std.time.sleep(1.0)` without an import is a compile-time error.
- **Aliasing:** `as` for module and symbol aliases.
- **Multi-Line Imports:** A list of imported symbols may be wrapped in parentheses, which lets it span several lines (indentation and newlines are ignored inside them, and a trailing comma is allowed): `from quests.herbs import (Herb, HerbKind, gather)`.
- **Re-exports:** `@public from ... import ...`.
- **Packages:** Imported by their package name (Section 1).
- **Circular Imports (Two-Pass Resolution):** Mutually recursive imports are allowed for types, traits, and functions. Cyclic `comptime` definitions, cyclic inheritance, cyclic trait bounds, cyclic supertraits, and infinite direct value-type containment remain compile-time errors.

### Standard Library and Host Declarations

- **`std` Declarations:** Every `std` module is declared by `.ath` files made of `@extern` declarations (and ordinary Athena code where a function is written in Athena). These files ship with the toolchain, in the `stdlib/` directory of the Athena repository, where `stdlib/<name>.ath` declares the module `std.<name>` and `stdlib/prelude.ath` the prelude. The type checker and editors therefore see the complete standard library API. Their content is specified in `STDLIB.md`.
- **Host Declarations:** A host exposes its API the same way, through `.ath` declaration files (for example `scripts/host/game.ath`).
- **Allowed Modules:** The compiler receives the list of modules the target host registers (standalone CLI: all `std` modules). Importing a module outside that list is a compile-time error.

```
// File: scripts/engine/vec2.ath (module: engine.vec2)
@public
struct Vec2:
    @public
    attr x: float = 0.0
    @public
    attr y: float = 0.0

    @public
    @constructor
    def new(self, x: float, y: float):
        self.x = x
        self.y = y
```

```
// File: scripts/engine/math.ath (module: engine.math)
@public
from engine.vec2 import Vec2

@public
comptime PI: float = 3.14159265
```

```
// File: scripts/app/main.ath (module: app.main)
import engine.math as math
from engine.math import Vec2
from engine.math import Vec2 as Point2D

def main():
    const origin = Vec2.new(0.0, 0.0)
    const target = Point2D.new(1.0, 2.0)
    print(origin.x)
    print(target.y)
    print(math.PI)
```

---

## 11. Generics

Generics use `[...]`, with trait bounds, compile-time value parameters, and a single shared bytecode body per generic declaration.

### Syntax and Constraints

- **Supported Targets:** Functions, `struct`, `class`, `enum`, `trait` (including `trait From[E]`), and **non-virtual methods**: methods of structs and enums, and `@private`, `@static`, or `@final` methods of classes. Virtual methods and trait methods cannot declare their own type parameters.
- **Trait Bounds:** `[T: Printable]`, `[T: Printable + Comparable]`.
- **Compile-Time Value Parameters:** `[T, comptime N: int]`.
- **Type Arguments:** Inferred for generic functions, methods, and type constructors from the arguments or the expected type (`max_value(a, b)`, `List.with_capacity(n)`, `Pair.new(1, "ok")`). Explicit brackets are required only when inference is ambiguous (`max_value[int](a, b)`, `Pair[int, str].new(...)`).
- **`const T` Arguments:** Allowed only for `Option`, `Result`, and `Weak` (Section 4).
- **Universal Operations:** `==` / `!=` are available on any `T` (every type is `Equatable`). Ordering operators require `T: Comparable`; `Dict[K, V]` and `Set[T]` require `Hashable`; `.clone()` requires `T: Cloneable`.

### Compilation Model (Single Body + Type Descriptors)

- **Tagged Values:** VM values are tagged (`Value` enum) and every composite record carries its runtime `TypeId`. Generic bodies therefore operate on any instantiation without monomorphization.
- **Type Descriptors:** Each type parameter of a generic function or method receives a hidden **type descriptor** argument; each instance of a generic type stores its descriptors in a hidden header. A descriptor contains:
  - the concrete `TypeId`,
  - the **witness tables** for every trait bound (O(1) trait method dispatch),
  - the values of `comptime` value parameters (e.g., `N`).
- **Reflection Integration:** `type_of[T]()` simply reads the descriptor of `T`.
- **Compact Output:** One bytecode body per generic declaration keeps compilation fast and payloads small for hot reload and WebAssembly delivery.

```
def log_larger[T: Printable + Comparable](a: T, b: T):
    if a >= b:
        print(a.to_str())
    else:
        print(b.to_str())

struct Pair[A, B]:
    @public
    attr first: A
    @public
    attr second: B

    @public
    @constructor
    def new(self, first: A, second: B):
        self.first = first
        self.second = second

    // Generic non-virtual method
    @public
    def map_first[C](self, f: fn(A) -> C) -> Pair[C, B]:
        return Pair.new(f(self.first), self.second)

struct FixedBuffer[T, comptime N: int]:
    @private
    attr items: Array[T, N]

    @public
    @constructor
    def from_array(self, items: Array[T, N]):
        self.items = items

    @public
    def len(self) -> int:
        return N

trait Default:
    @public
    @static
    def default() -> Self

def make_all[T: Default](count: int) -> List[T]:
    let out: List[T] = List.with_capacity(count)
    for _ in 0..count:
        out.push(T.default())
    return out
```

### Object Safety and Variance

- **Object Safety:** Traits whose methods reference `Self` in parameter or return position, or that declare `@static` methods, are valid as generic bounds but **cannot** be used as variable or parameter types (`const x: Comparable = ...` is a compile-time error). Default methods do not affect object safety unless they reference `Self` in their signature. A trait is object-safe only if all its supertraits are.
- **Generic Invariance:** `List[Merchant]` is not a subtype of `List[Entity]`; a `List[Entity]` can hold any subtype of `Entity`.

```
let entities: List[Entity] = []
entities.push(Merchant.default())
entities.push(Npc.default())
```

---

## 12. Function Types and Closures

Functions are first-class values in v1.

### Function Types

- **Syntax:** `fn(int, str) -> bool`, `fn() -> void`, `fn(Item) -> const List[int]`, `async fn() -> int`.
- **Values:** A function type is a reference type (Section 8). Named functions, `@static` methods, lambdas, and nested functions convert to function values. Bound methods are created with a lambda (`fn(): npc.greet("hi")`).
- **Calls:** `f(x)`, with positional arguments only (parameter names are not part of a function type). Function values cannot have `let` parameters in v1.
- **Equality:** By identity.

### Lambdas and Nested Functions

- **Lambda (single expression):** `fn(a: int, b: int) -> int: a + b`. The body is one expression; the lambda may span several lines when wrapped in parentheses.
- **Lambda Type Inference:** When a lambda appears where a function type is expected (argument, annotated binding, return), its parameter and return types may be omitted: `items.sort_by(fn(a, b): a.price.compare(b.price))`. Without an expected type, all types must be written.
- **Discarded Lambda Results:** When the expected function type returns `void` and the lambda's expression has another type, the value is discarded without warning (`task.on_done(fn(r): visited.remove(id))`). A `Result` is the exception: it is a compile-time error, so the error must be handled in a nested function.
- **Nested `def` (multi-line):** A `def` declared inside a function body is a closure over its enclosing scope and can be used as a function value.
- **`async` Lambdas:** `async fn(...) -> T: expr` produce async function values (Section 13).

### Nested Function Rules

1. **Direct recursion is allowed:** inside its own body, a nested function's name refers to itself.
2. **Mutual recursion between nested functions is forbidden** and will not be added. A nested function cannot reference a nested function declared after it ("used before its declaration"). Mutually recursive helpers are written at module level, or as `@private @static` methods of a class.
3. **A nested function captures only bindings declared before it** in the enclosing scope.

```
def count_nodes(root: Node) -> int:
    def walk(n: Node) -> int:
        let total = 1
        for child in n.children:
            total += walk(child)       // valid: direct recursion
        return total
    return walk(root)

// def parity(n: int) -> bool:
//     def is_even(k: int) -> bool:
//         return if k == 0: true else: is_odd(k - 1)    // compile-time error: 'is_odd' used before its declaration
//     def is_odd(k: int) -> bool:
//         return if k == 0: false else: is_even(k - 1)
//     return is_even(n)
```

### Capture Rules

- **By Value:** Closures capture variables by value at creation time (the handle for reference types, a copy-on-write copy for value types). The access mode is preserved: a variable captured from a readonly path stays readonly inside the closure.
- **`let` Locals:** A `let` local of a **reference type** may be captured: the closure receives the current handle (mutable), so mutations of the object are shared, but later reassignments of the local are not seen by the closure. Capturing a `let` local of a **value type** is a compile-time error (it would silently capture a stale copy).
- **`self` in `let self` Methods of Classes:** Inside a `let self` method of a **class**, `self` may be captured; the closure receives the instance handle with mutable access. In a `let self` method of a struct or enum, capturing `self` is a compile-time error (it is a value).
- **`let` Parameters of Reference Type:** In any function, synchronous or `async`, a `let` parameter of reference type may be captured with mutable access, provided the function **never reassigns** that parameter. In an `async` function this always holds, since such parameters cannot be reassigned (Section 8). In a synchronous function, a reassignment anywhere in the body makes every capture of that parameter a compile-time error, and the error points to the reassignment: the caller would receive the new object through write-back while the closure kept the old one. A `let` parameter of value type can never be captured.

```
def track(let visited: Set[int], task: Task[void], id: int):
    task.on_done(fn(r): visited.remove(id))     // valid: 'visited' is never reassigned

def reset_and_track(let visited: Set[int], task: Task[void], id: int):
    task.on_done(fn(r): visited.remove(id))     // compile-time error: see the reassignment below
    visited = {}                                // reassignment of a captured 'let' parameter
```
- **Weak Capture (`fn[weak self]`):** Inside a method of a class, `fn[weak self](params): expr` captures `self` through a `Weak` reference. When the closure is called after the object has been collected, the call does nothing. A weak-capturing lambda must return `void`. This is the recommended form for subscriptions to long-lived event buses.
- **Forbidden Captures:** `let` parameters of value type, `let` parameters of reference type that the function reassigns, slices, and `let` locals of value types (compile-time error). To share mutable scalar state with a closure, store it in a reference type (`class`, `List`, `Dict`, `Cell`).
- **Module State Is Not Captured:** Module `let` bindings are accessed live (Section 4).
- **Captured references are GC roots** of the closure object.

```
def sort_shop(let items: List[Item]):
    items.sort_by(fn(a, b): a.price.compare(b.price))

def make_counter() -> fn() -> int:
    const state: Cell[int] = Cell.new(0)   // reference type: the closure captures the handle

    def next() -> int:
        state.set(state.get() + 1)
        return state.get()

    return next

class Door:
    @private
    attr locked: bool = true

    @public
    def unlock(let self):
        self.locked = false

    @public
    def bind(let self, let bus: EventBus):
        bus.on("open_door", fn(id): self.unlock())   // valid: 'self' captured as a mutable handle

    @public
    def bind_weak(let self, let bus: EventBus):
        bus.on("open_door", fn[weak self](id): self.unlock())   // does not keep the door alive
```

---

## 13. Coroutines, Generators, and Tasks

Athena provides cooperative, **stackful** coroutines scheduled by the VM. They are designed for game logic that spans time: quest flows, cutscenes, dialogue choices, ability cooldowns, and timers.

### Async Functions (`async def`, `await`)

- **Colored Functions:** Only `async def` functions (and `async fn` lambdas) may contain `await`. `await` is valid only on calls to async functions or on async function values.
- **Async Methods:** Instance methods, including virtual, abstract, `@final`, and trait methods, may be `async`. Being `async` is part of the signature: an override or a trait implementation must keep it exactly (a synchronous override of an `async` method, or the reverse, is a compile-time error). A trait declaring `async` methods remains object-safe, and a call through a trait-typed value is awaited or spawned like any async call. `@static` methods may be `async` (`Task.race`, `Task.all`); constructors cannot.
- **Stackful Suspension:** An `await` suspends the whole task, including every async frame on its stack, and resumes it later at the same point.
- **Host-Provided Async Functions:** `@extern async def` declares a host function that may complete later (timers, network, player input). The VM suspends the calling task and returns control to the host.
- **Calling an Async Function From Sync Code:** Only via `spawn` (no `await` outside `async def`).
- **`let` Parameters:** Reference types only, never reassigned, no write-back (Section 8).

### Tasks (`spawn`, `Task[T]`)

- **`spawn f(args)`** creates a new task running async function `f` and returns a `Task[T]` handle. It can be used in sync or async code.
- **Start Time:** `spawn` only enqueues the task at the end of the scheduler's FIFO queue. The task runs no code until the scheduler reaches it during a later `vm.run_tasks(fuel)`; in particular, it never runs before the spawning code reaches its own next suspension point or returns to the host.
- **Spawn Arguments:** Passed by value; readonly views of references are allowed. `let` arguments are allowed **for reference types only** (the task receives a mutable handle). `let` arguments of value types and slices are compile-time errors.
- **Task API:**
  - `task.is_done() -> bool`
  - `task.cancel()`: requests cancellation (see below). No effect on a finished task.
  - `task.on_done(f: fn(Result[T, TaskError]) -> void)`: registers a callback run once the task ends, whatever the outcome, including a cancellation before the task started. Callbacks run in registration order, synchronously, before any `join()` caller resumes. Registering on a finished task runs `f` at the next `vm.run_tasks`.
  - `async def join(self) -> Result[T, TaskError]` where `TaskError` has the variants `Cancelled = 10` and `Trapped(message: str) = 20`. `TaskError` implements `Printable` and `Error`: its text is `task cancelled` or `task trapped: <message>`.
  - `@static async def race(tasks: List[Task[T]]) -> (int, Result[T, TaskError])`: waits for the first task to finish (by any outcome), cancels all others, and returns the winner's index and outcome. An empty list raises `VmTrap::InvalidArgument`.
  - `@static async def all(tasks: List[Task[T]]) -> List[Result[T, TaskError]]`: waits for every task; results keep the order of `tasks`.
- **Timeouts:** `std.time.with_timeout[T](seconds: float, f: async fn() -> T) -> Option[T]` (async) runs `f` as a child task and returns `None` if it has not finished in time, after cancelling it.
- **Trap Isolation:** A `VmTrap` inside a spawned task terminates **that task only**; it is reported to the host (`VmEvent::TaskTrapped`, with a stack trace) and to any `join()` caller as `TaskError.Trapped`.
- **Scheduling:** Tasks are run by the VM scheduler in FIFO order when the host drives it (`vm.run_tasks(fuel)`); execution is single-threaded and deterministic. A task resumed by `vm.resume(ticket, value)` is re-enqueued and continues during the next `vm.run_tasks`.

### Cancellation

- `task.cancel()` marks the task. If the task has not started yet, it ends immediately without running any of its code; its `on_done` callbacks still run with `Err(TaskError.Cancelled)`. Cleanup that must pair with work done by the spawning code therefore goes in `on_done`.
- Otherwise, the task is stopped at its current or next suspension point: the pending `await` does not return. Instead, the task **unwinds**: every pending `errdefer` and `defer` block runs, frame by frame from the innermost, in reverse declaration order (cancellation counts as an error exit for `errdefer`). The task then ends, and `join()` returns `Err(TaskError.Cancelled)`.
- Deferred blocks cannot `await` (Section 3), so unwinding always completes without suspending.
- **Pending Host Operations:** If the cancelled task was suspended in an `@extern async` call, the VM emits `VmEvent::TicketCancelled(ticket)` before unwinding, so the host can abort the operation (close a dialog, drop a request). A later `vm.resume` on that ticket has no effect and returns no error.

### Generators (`yield`)

- A non-async function returning `Generator[T]` may contain `yield value`. It becomes a lazy generator; `return` (without value) ends it.
- `yield` is valid only directly in the generator's own body (a generator suspends only its own frame).
- **Consumption:** `for x in gen:`, `while const x = gen.next():`, or `gen.next() -> Option[T]`.
- **Interior Mutability:** Like `Cell`, a generator can be advanced through a readonly view: `next()` is a readonly method. Its elements keep the access mode fixed by its type (`Generator[const T]` yields readonly views), which the function that created it decided, so no readonly view can leak.
- User types become iterable by implementing `Iterable[T]` with a generator method returning `Generator[self T]`, and mutably iterable by implementing `IterableMut[T]` (Section 5).
- **No Async Generators:** A generator cannot `await`. Streams of asynchronous events (network messages, input) are provided by the host as `@extern async def` functions and consumed with `while const x = await next_event():`.

```
// File: scripts/host/time.ath (module: host.time)
@public
@extern
async def wait_seconds(seconds: float)

@public
@extern
async def ask_choice(player: PlayerHandle, options: List[str]) -> int
```

```
from host.time import wait_seconds, ask_choice
from std.time import with_timeout

async def boss_intro(let boss: Npc, player: PlayerHandle) -> Result[void, Error]:
    boss.say("You should not have come.")
    boss.set_invulnerable(true)
    defer boss.set_invulnerable(false)
    await wait_seconds(2.0)

    const choices: List[str] = ["Flee", "Fight"]
    const answer = await with_timeout(10.0, async fn(): await ask_choice(player, choices))
    match answer:
        Some(0):
            player.teleport_to_town()
        _:
            boss.start_fight(player)
    return Ok()

def neighbors(x: int, y: int) -> Generator[(int, int)]:
    for dx in -1..=1:
        for dy in -1..=1:
            if dx != 0 or dy != 0:
                yield (x + dx, y + dy)

@public
def on_enter_arena(player: PlayerHandle):
    let boss = Npc.default()
    _ = spawn boss_intro(let boss, player)
```

### Rules and Limits

- **Persistence:** Suspended task state is **not serializable** in v1. Long-running gameplay progress (quest steps, cooldowns) must be persisted as data (e.g., an enum of quest steps with stable discriminants) and coroutines rebuilt from it after a server restart.
- **Host Re-entrancy:** A script may call a synchronous `@extern` function that itself calls back into the script (`vm.call` from inside the host function). Such nested calls share the current fuel budget, but they cannot suspend: an `await` reaching across a host frame raises `VmTrap::SuspendAcrossHostBoundary`.
- **Fuel Policy:** See Section 15 (`FuelPolicy::Yield` turns fuel exhaustion into a suspension point).

---

## 14. Custom Decorators, Documentation, and Runtime Reflection (`std.reflect`)

User-defined decorators provide **statically typed, compile-time metadata** (similar to C# attributes). Paired with `///` documentation comments and the optional `std.reflect` module, they enable pure-script serializers, validators, ORMs, editor inspectors, and console commands.

### Declaring Custom Decorators (`@decorator struct`)

A `struct` marked `@decorator` can annotate `class`, `struct`, `enum`, `trait`, `attr`, `def`, `@constructor`, and `@static` declarations:

- **Pure Compile-Time Data:** Fields use primitives (`int`, `float`, `bool`, `char`, `str`), unit-only enums, tuples, `Array[T, N]`, or `Option[T]` of those types.
- **Direct Field Instantiation:** No custom constructors; fields are initialized from `comptime` arguments (positional or named), falling back to defaults.
- **Marker Decorators:** A decorator with no required fields may omit parentheses (`@Serialize`).
- **Single Instance per Target (v1):** A given decorator type may appear at most once on a declaration.
- **Zero Runtime Overhead:** Decorator instances are stored in the `CompiledModule` metadata table.

```
// File: scripts/orm/meta.ath (module: orm.meta)

/// Maps a class to a database table.
@public
@decorator
struct Table:
    @public
    attr name: str

@public
@decorator
struct Column:
    @public
    attr primary_key: bool = false
    @public
    attr nullable: bool = false

@public
@decorator
struct Ignore:
    pass
```

```
// File: scripts/app/models.ath (module: app.models)
from orm.meta import Table, Column, Ignore

/// A persisted player account.
@public
@Table(name = "players")
class PlayerRecord:
    @public
    @Column(primary_key = true)
    attr id: int = 0

    /// Unique login name.
    @public
    @Column
    attr username: str = ""

    @private
    @Ignore
    attr session_cache: str = ""

    impl Validatable:
        def validate(self) -> Result[void, Error]:
            if self.username.is_empty():
                return Err("username must not be empty")
            return Ok()
```

### Capabilities

Reflection is capability-gated per VM instance:

| Capability | Grants | Standalone CLI | Embedded Default |
| :--- | :--- | :--- | :--- |
| **`std.reflect`** | Metadata, decorators, docstrings, read/write access to `@public` members, `invoke` on `@public` methods | Enabled | Host decides |
| **`std.reflect.private`** | Additional access to `@private` / `@protected` members | Enabled | Host decides |

Without `std.reflect.private`, `fields()` / `methods()` still list non-public members with their `visibility()`, but `get_field`, `set_field`, and `invoke` on them return `Err(...)`.

**Always-Known Declarations:** The declarations of `std.reflect` are always known to the compiler and its types always exist in the VM, because the prelude refers to them (`Migratable` takes a `ReflectObject`). Only the operations listed above depend on capabilities. A user module that imports `std.reflect` still needs it among the host's allowed modules.

**Migration Exception:** Inside `Migratable.migrate`, the `old: ReflectObject` argument is always available in read-only form, whatever the VM's capabilities. Without the `std.reflect` capability, it supports `type_info()`, `get_field`, and the read-only accessors of the values it returns, and nothing else.

### Lazy Dynamic Value Inspection (`ReflectValue`)

- **`ReflectValue` Variants:** `Void`, `Bool(value: bool)`, `Int(value: int)`, `Float(value: float)`, `Char(value: char)`, `Str(value: str)`, `Tuple(list: ReflectList)`, `Struct(obj: ReflectObject)`, `Class(obj: ReflectObject)`, `ListValue(list: ReflectList)`, `ArrayValue(list: ReflectList)`, `SetValue(list: ReflectList)`, `DictValue(dict: ReflectDict)`, `Enum(val: ReflectEnum)`, `OptionValue(opt: ReflectOption)`, `ResultValue(res: ReflectResult)`, `Opaque(info: TypeInfo)`. The six collection-like variants carry a `Value` suffix because prelude names cannot be variant names (Section 9). Their discriminants are `10`, `20`, `30`, ... in the order listed.
- **`Opaque`** covers every value without structural inspection: function values, `Weak`, `Task`, `Generator`, `Cell`, `Range`, `@extern class` handles, and `std` types such as `Bytes`.
- **`reflect[T](value: T) -> ReflectValue`** wraps any value. Handles obtained through a readonly path are readonly.
- **Runtime Concrete Type & Cycle Detection:** `obj.type_info()` returns the actual runtime subclass; `obj.identity() -> int` returns the object's identity number (Section 8), which is never reused.

### Safe Dynamic Mutation, Hydration, and Invocation

- **`set_field[T](let target: T, field: FieldInfo, value: ReflectValue) -> Result[void, Error]`:** Requires a mutable place passed with `let` at the call site, validates the runtime type of `value`, respects copy-in / copy-out on value types, respects `@public(get)` (writing such a field from outside its type returns `Err`), and respects capabilities.
- **`construct[T](fields: Dict[str, ReflectValue]) -> Result[T, Error]`:** Hydrates a `class` or `struct` from a field map. Missing fields fall back to `attr` defaults; missing required fields, type mismatches, inaccessible private fields, or `@abstract` / `@extern` targets return `Err(...)`. If `T: Validatable`, `validate()` runs on the result and its error is returned on failure.
- **`method.invoke[T](let target: T, args: List[ReflectValue]) -> Result[ReflectValue, Error]`:** Calls an instance method dynamically. The target must be passed with `let` if the method is `let self`. Argument count and types are checked at runtime and mismatches return `Err`. `method.invoke_static(args)` calls a `@static` method. Async methods return `Err` in v1.

### Complete `std.reflect` Signatures

| Item | Signature | Notes |
| :--- | :--- | :--- |
| `type_of` | `def type_of[T]() -> TypeInfo` | Reads the type descriptor |
| `reflect` | `def reflect[T](value: T) -> ReflectValue` | `T` inferred |
| `construct` | `def construct[T](fields: Dict[str, ReflectValue]) -> Result[T, Error]` | |
| `set_field` | `def set_field[T](let target: T, field: FieldInfo, value: ReflectValue) -> Result[void, Error]` | |
| `Visibility` | `enum Visibility: Public = 10, Protected = 20, Private = 30` | |
| `TypeKind` | `enum TypeKind: Primitive = 10, Struct = 20, Class = 30, Enum = 40, Trait = 50, Collection = 60, Function = 70, Extern = 80` | |
| `TypeInfo.name` | `def name(self) -> str` | Unqualified name |
| `TypeInfo.path` | `def path(self) -> str` | Module-qualified name (`app.models.PlayerRecord`) |
| `TypeInfo.kind` | `def kind(self) -> TypeKind` | |
| `TypeInfo.docstring` | `def docstring(self) -> Option[str]` | `///` text |
| `TypeInfo.parent` | `def parent(self) -> Option[TypeInfo]` | Classes only |
| `TypeInfo.traits` | `def traits(self) -> List[TypeInfo]` | Implemented traits |
| `TypeInfo.is_subtype_of` | `def is_subtype_of(self, other: TypeInfo) -> bool` | |
| `TypeInfo.fields` | `def fields(self) -> List[FieldInfo]` | Declaration order, inherited first |
| `TypeInfo.methods` | `def methods(self) -> List[MethodInfo]` | |
| `TypeInfo.variants` | `def variants(self) -> List[VariantInfo]` | Enums only |
| `TypeInfo.get_decorator` | `def get_decorator[D](self) -> Option[D]` | |
| `FieldInfo` | `name() -> str`, `visibility() -> Visibility`, `is_static() -> bool`, `is_get_only() -> bool`, `type_info() -> TypeInfo`, `has_default() -> bool`, `docstring() -> Option[str]`, `get_decorator[D]() -> Option[D]` | |
| `MethodInfo` | `name() -> str`, `visibility() -> Visibility`, `is_static() -> bool`, `is_async() -> bool`, `is_mutating() -> bool`, `params() -> List[ParamInfo]`, `return_type() -> TypeInfo`, `docstring() -> Option[str]`, `get_decorator[D]() -> Option[D]`, `invoke[T](let target: T, args: List[ReflectValue]) -> Result[ReflectValue, Error]`, `invoke_static(args: List[ReflectValue]) -> Result[ReflectValue, Error]` | `is_mutating` is `true` for `let self` |
| `ParamInfo` | `name() -> str`, `type_info() -> TypeInfo`, `has_default() -> bool`, `is_let() -> bool` | |
| `VariantInfo` | `name() -> str`, `discriminant() -> int`, `fields() -> List[FieldInfo]` | |
| `ReflectObject` | `type_info() -> TypeInfo`, `identity() -> int`, `is_readonly() -> bool`, `get_field(field: FieldInfo) -> Result[ReflectValue, Error]` | |
| `ReflectList` | `len() -> int`, `get(i: int) -> Option[ReflectValue]`, `iter() -> Generator[ReflectValue]` | Lists, arrays, sets, tuples |
| `ReflectDict` | `len() -> int`, `get(key: ReflectValue) -> Option[ReflectValue]`, `items() -> Generator[(ReflectValue, ReflectValue)]` | |
| `ReflectEnum` | `variant() -> VariantInfo`, `get_field(name: str) -> Option[ReflectValue]` | |
| `ReflectOption` | `is_some() -> bool`, `value() -> Option[ReflectValue]` | |
| `ReflectResult` | `is_ok() -> bool`, `ok() -> Option[ReflectValue]`, `err() -> Option[ReflectValue]` | |

```
// File: scripts/orm/serializer.ath (module: orm.serializer)
from std.reflect import type_of, reflect, ReflectValue, ReflectObject
from orm.meta import Table, Ignore

def format_value(val: ReflectValue) -> Result[str, Error]:
    return match val:
        ReflectValue.Int(n): Ok(f"{n}")
        ReflectValue.Float(x): Ok(f"{x}")
        ReflectValue.Bool(b): Ok(f"{b}")
        ReflectValue.Str(s): Ok(f"'{s}'")
        ReflectValue.Struct(obj) | ReflectValue.Class(obj): format_object(obj)
        _: Err("Unsupported reflection value")

def format_object(obj: ReflectObject) -> Result[str, Error]:
    const info = obj.type_info()
    let pairs: List[str] = []

    for field in info.fields():
        if field.get_decorator[Ignore]().is_some():
            continue
        const raw = try obj.get_field(field)
        const formatted = try format_value(raw)
        pairs.push(f"{field.name()}={formatted}")

    const sep = ", "
    const body = pairs.join(sep)
    return Ok(f"{info.name()}({body})")

@public
def build_insert_sql[T](record: T) -> Result[str, Error]:
    const info = type_of[T]()
    const table = info.get_decorator[Table]() else:
        return Err("Missing @Table decorator")

    match reflect(record):
        ReflectValue.Class(obj) | ReflectValue.Struct(obj):
            const preview = try format_object(obj)
            return Ok(f"INSERT INTO {table.name} -> {preview}")
        _:
            return Err("Expected a class or struct")
```

---

## 15. Bytecode VM, Host Embedding, and `@extern`

### Execution and Sandboxing

- **Instruction Budget (Fuel):** The host configures a fuel budget per invocation or per scheduler run, with a **fuel policy**:
  - `FuelPolicy::Trap`: exhaustion raises `VmTrap::FuelExhausted` and terminates the current task.
  - `FuelPolicy::Yield`: exhaustion suspends the current task at the next safepoint (call or loop back-edge); it resumes when the host provides more fuel. Synchronous host-reentrant calls (Section 13) always use `Trap`.
- **Fuel Cost Model:** Costs are part of the bytecode format and frozen per format version, so every implementation suspends at the same points:
  - every opcode has a fixed cost (1 for most; listed per opcode in `BYTECODE.md`, bytecode format 1.0);
  - native operations whose work grows with their input (`sort`, `filter`, `join`, string search, `Dict` re-hashing, `Array.filled`, ...) cost a base amount plus an amount proportional to the elements or bytes processed;
  - allocations cost a base amount plus an amount proportional to their estimated size;
  - an `@extern` call costs a base amount plus a cost declared by the host at registration.
- **Memory and Depth Caps:** Per-VM heap limit in estimated bytes and per-task frame depth limit (Section 8).
- **Execution Status:** `vm.call(...)` returns `VmStatus::Done(value) | Suspended(task) | Trapped(trap)`; a suspended call continues in the scheduler, driven by `vm.run_tasks(fuel)`, and its result arrives as a `VmEvent`. The host completes an `@extern async` operation with `vm.resume(ticket, value)`. The complete API is specified in `EMBEDDING.md`.
- **Architecture Requirement:** Call frames live on per-task heap stacks; script-to-script calls never recurse on the Rust stack. This is what makes stackful suspension, fuel yielding, and the depth cap possible.

### Trapped Runtime Errors (`VmTrap`)

Traps cleanly halt the current task and are returned to the host as structured errors, never as host panics:

`IntegerOverflow`, `DivisionByZero`, `InvalidFloatToIntCast`, `InvalidShift`, `InvalidArgument`, `IndexOutOfBounds`, `MissingKey`, `SliceInvalidated`, `InvalidUtf8Boundary`, `ConcurrentModification`, `ExclusivityViolation`, `StaleHandle`, `MissingSymbol`, `AssertionFailed`, `Unreachable`, `OutOfMemory`, `StackOverflow`, `FuelExhausted`, `SuspendAcrossHostBoundary`.

### Debug Information and Diagnostics

- **Position Table:** Every `CompiledModule` contains a mandatory table mapping each bytecode offset to its source file, line, and column.
- **Stack Traces:** Every `VmTrap` carries the trap kind, its message, and the stack trace of the trapped task (module, function, line, column for each frame). `athena run` prints it; embedded hosts receive it in `VmStatus::Trapped` and `VmEvent::TaskTrapped`.
- **Roadmap:** A Debug Adapter Protocol (DAP) server providing breakpoints, stepping, and variable inspection is planned for a later version.

### Determinism Guarantees

The same bytecode, given the same inputs (including the hash seed) and host responses, produces **bit-identical results** on every native and `wasm32` target:

- Basic float operations follow IEEE 754 strictly; every `std.math` function (`sin`, `cos`, `sqrt`, `pow`, `atan2`, ...) is implemented through a pure-Rust `libm`, never through the platform's math library.
- `NaN` payload bits are not observable from scripts.
- **Float-to-String Conversion:** `print`, f-strings, `to_str()`, and `std.json.stringify` write a `float` in a single normative form:
  - **Digits:** the shortest sequence of decimal digits that reads back as the same `f64` (round-to-nearest-even when parsing); among several shortest sequences, the one closest to the exact value.
  - **Layout:** let `x` be the decimal exponent of the first digit (`123.4` has `x = 2`, `0.05` has `x = -2`). If `-7 < x < 21`, the value is written in **fixed notation** with at least one digit after the point: `2.0`, `0.5`, `-12.75`, `0.000001`, `100000000000000000000.0`. Otherwise it is written in **scientific notation**, one digit before the point and at least one after, then `e` and the exponent with no `+` sign and no leading zeros: `1.0e21`, `1.5e-7`, `-2.25e100`.
  - **Special values:** `-0.0` is written `-0.0`; `NaN` is written `NaN`; infinities are written `inf` and `-inf`.
  - Every finite form is a valid Athena float literal that reads back as the same value, and a float never prints like an `int`: `2.0` is never written `2`.
  - `std.text.format_float` remains the way to choose a number of decimals.
- `Dict` and `Set` iteration follows insertion order. `sort` and `sort_by` are stable and `compare` on `float` follows the total order.
- **Hash Seed:** The seed used by `Hashable.hash()` and by `Dict` / `Set` tables is a **mandatory VM configuration input** (`VmConfig::hash_seed`). Scripts observe hash values that depend only on content and seed. A host that wants hash-flooding protection draws a random seed per process and records it to replay a session. The standalone CLI uses `0` unless `--hash-seed` is given. Because `hash()` depends on the seed, it must not be used for procedural generation or for persisted data; use the seed-independent functions of `std.hash` instead.
- Task scheduling is FIFO and single-threaded; GC timing is unobservable; fuel costs are fixed per bytecode format version.
- `std.random` exposes only explicitly seeded generators (`Rng.seeded(seed)`); there is no global random source.

### Native Interop (`@extern`)

| Declaration | Syntax | Role |
| :--- | :--- | :--- |
| **`@extern def`** | Bodyless signature | Calls a native Rust function via a dedicated `CallExtern` instruction |
| **`@extern async def`** | Bodyless async signature | Host operation that may complete later; suspends the calling task |
| **`@extern class`** | Class block with bodyless methods only (each implicitly `@extern`) | Opaque host-managed handle |
| **`@extern const`** | Typed module-level declaration with no initializer | Read-only value injected by the host at VM startup |

- **No Mutable `@extern let` Globals:** Expose getter/setter `@extern def` functions instead.
- **Load-Time Contract Verification:** Every module embeds the table of its required `@extern` symbols (qualified path and exact signature); the VM verifies them all at load time.
- **Stale Handles:** An `@extern class` value is a generational key into a host table. Calling a method on a handle whose host object has been destroyed raises `VmTrap::StaleHandle`. Every `@extern class` automatically exposes `is_alive() -> bool`. Hosts can subscribe to an `on_release` notification when the GC collects the last script reference to a handle.

### Generic `@extern` Classes

An `@extern class` may be generic (`@extern class Deque[T]`, `@extern class Heap[T: Comparable]`):

- The Rust implementation receives the **type descriptor** of each type parameter as a hidden first argument of every method, exactly as a script generic does (Section 11).
- When the native code needs a trait method of `T` (for example `compare` for `Heap`), it calls it through `vm.call_witness(descriptor, method, args)`. These calls are ordinary script calls: they consume fuel, may trap, and follow the re-entrancy rules of Section 13 (no suspension).
- Methods of a generic `@extern class` may use `self T` and `const T` like script methods.

### The `@extern` Boundary

Every Athena type may cross the boundary **except `Slice[T]`** (a compile-time error in an `@extern` signature). Values received by Rust are valid for the duration of the call; a host that keeps one longer converts it to a `Root<T>`.

| Athena | Rust side | Crossing |
| :--- | :--- | :--- |
| `int`, `float`, `bool`, `char`, `void` | `i64`, `f64`, `bool`, `char`, `()` | Copied |
| `str` | `&str` in, `String` out | Copied |
| `struct`, `enum`, tuple, `Array[T, N]`, `Range[T]` | Rust types implementing `FromAthena` / `IntoAthena` (derive macro) | Copied |
| `Option[T]`, `Result[T, E]` | `Option<T>`, `Result<T, E>` | Copied (payloads follow their own rule) |
| `List[T]`, `Dict[K, V]`, `Set[T]` | `ListRef<T>`, `DictRef<K, V>`, `SetRef<T>` | Shared handle |
| `class` instance | `ObjRef<T>` | Shared handle |
| Readonly view of any reference type | `ConstRef<T>` | Shared handle without mutating methods |
| Function value | `FnHandle` (called with `vm.call_fn`) | Shared handle |
| `Weak[T]`, `Task[T]`, `Generator[T]`, `Cell[T]` | `WeakHandle<T>`, `TaskHandle<T>`, `GenHandle<T>`, `CellRef<T>` | Shared handle |
| `@extern class` | The host's own type, through its generational key | Handle |
| `Slice[T]` | — | Forbidden |

### Host Embedding API (Rust)

- **`VmConfig`:** Heap limit, frame depth limit, fuel policy, GC threshold, **hash seed**, registered modules, and capabilities.
- **`Root<T>`:** A pinned handle (RAII guard registered in the host root table) that keeps a script object alive while Rust holds it.
- **`WeakHandle<T>`:** A generational key that does not keep the object alive; `get()` returns `Option`.
- **GC Control:** `vm.gc_step(budget)`, `vm.collect()`, configurable allocation threshold.
- **Scheduler Control:** `vm.run_tasks(fuel)`, `vm.resume(ticket, value)`, `VmEvent` stream (`TaskTrapped`, `TaskFinished`, `TicketCancelled`).
- **Thread Model:** A `Vm` is single-threaded but `Send` (the heap uses `slotmap` keys, not `Rc`), so it can be moved between worker threads between calls.

### Standalone Standard Library vs. Embedded Host API

- **Standalone Mode (CLI):** Registers `std.io`, `std.fs`, `std.env`, `std.time`, `std.math`, `std.random`, `std.text`, `std.bytes`, `std.collections`, `std.json`, `std.reflect`, and `std.reflect.private` (see `STDLIB.md`).
- **Embedded Mode (Host Engine / WASM):** The host registers only the modules a script may access (for example `std.math`, `std.collections`, and `host.game`, but not `std.fs`). Capability-based sandboxing is enforced structurally at compile time and at load time.

```
// File: scripts/host/game.ath (module: host.game)
@public
@extern
class PlayerHandle:
    @public
    def get_name(self) -> str
    @public
    def give_gold(let self, amount: int) -> Result[void, Error]

@public
@extern
const TICK_RATE: float

@public
@extern
def find_player(id: int) -> Option[PlayerHandle]
```

```
// File: scripts/quests/reward.ath (module: quests.reward)
import host.game as game

@public
def grant_quest_reward(player_id: int, reward_gold: int) -> Result[void, Error]:
    let player = game.find_player(player_id) else:
        return Err("Player not found")

    if not player.is_alive():
        return Err("Player disconnected")

    try player.give_gold(reward_gold)
    print(player.get_name())
    print(game.TICK_RATE)
    return Ok()
```

### Hot Reload With Live State

- **Granularity:** Module. The new bytecode is fully type-checked and its `@extern` contracts re-verified before any change is applied; a failed reload leaves the VM untouched.
- **Code Versioning:** Frames currently executing old bytecode (including suspended tasks and generators) finish on the old version, which stays alive while referenced. **Closures and function values keep the code they were created with.** New calls by name use the new version.
- **Removed Symbols:** A call from old code to a function that no longer exists in the new version raises `VmTrap::MissingSymbol`.
- **Instance Migration:** During a stop-the-world pass, every live instance of a changed type is migrated by matching fields **by name**:
  - added field with a default value → initialized with the default;
  - removed field → discarded;
  - added field without a default, or a field whose type changed → reload rejected, unless the type implements `Migratable`;
  - enum values are matched **by discriminant**, never by variant name: a variant renamed with the same discriminant keeps its live values; a discriminant that no longer exists while a live value uses it → reload rejected, unless the type implements `Migratable`.
- **Discriminant Changes:** `athena check --previous <dir>` compares the current modules with a previous version and reports, as errors, every existing variant whose discriminant changed, since such a change breaks both live migration and saved data.
- **Module State Migration:** Module `let` bindings and `@static attr` fields migrate by name (Section 4).
- **Re-hashing:** Every `Dict` and `Set` whose key type changed (fields or `Hashable` implementation) is re-hashed during the same pass.
- **Custom Migration:** `impl Migratable:` with `@static def migrate(old: ReflectObject) -> Result[Self, Error]` takes over migration for its type; an `Err` rejects the reload. `old` is always readable (Section 14).
- **`@on_reload` Functions:** A module may declare module-level functions marked `@on_reload`, taking no parameters and returning `void`. After a successful reload and its migration pass, the VM calls the `@on_reload` functions of every reloaded module, in import-dependency order. They typically clear and re-register event handlers, whose closures would otherwise keep the old code. A trap in an `@on_reload` function is reported to the host but does not undo the reload.
- **Standalone Use:** Hot reload is a VM capability, not an engine feature. The standalone CLI performs no reload by itself, so `@on_reload` functions simply never run there; any tool that drives a VM (an engine, an editor, a watch mode) can trigger reloads.

---

## 16. Testing

- **`@test` Functions:** A module-level function marked `@test` takes no parameters and returns `void` or `Result[void, E]` with `E: Error`. It may be `async`. It may stay `@private`.
- **Outcome:** A test fails if it returns `Err`, if an `assert` fails, or if any `VmTrap` occurs; otherwise it passes.
- **Running:** `athena test` runs every test of the project; `athena test path/to/file.ath` runs only the tests of that file. Tests run in a fresh VM each, with the standalone capabilities and a hash seed of `0` (Section 1).
- **Location:** A `@test` function may live in the module it tests, which gives it access to private declarations; this is the recommended way to test private code. Tests may also live in separate files.
- **Test Doubles for Host Modules:** For a host module declared in `host/world.ath`, a file `host/world.mock.ath` provides script implementations of its `@extern` declarations (same names and signatures, with bodies). `athena test` loads the `.mock.ath` file in place of the host module; other commands ignore it. A host module without a mock cannot be imported by code under test.
- **Mock Conformity:** `athena test` checks that every declaration of the real host module exists in its mock with the same signature, and reports each missing or different one as an error. A mock may add members (a test constructor, inspection fields, module state); these are visible only from `@test` functions and other `.mock.ath` files, and any other code that uses them is rejected, under `athena test` too.
- **Test Clock:** Under `athena test`, the time source is a manual clock starting at `0.0`. `std.testing.advance_time(seconds)` advances it and runs the tasks whose deadlines have passed, so `sleep(10.0)` completes instantly.
- **Builds:** `@test` functions and anything used only by them are excluded from `athena build` output, **including imports**. An import used only by `@test` functions may name `std.testing` or members that exist only in a mock module; if non-test code uses such an import, the build fails with an error at the line of that use.
- **Specification Examples:** Every code example of this document must compile and run with the declarations of the preceding examples. They are part of the toolchain's test suite.

```
// File: scripts/quests/registry_test.ath
from quests.registry import try_begin, finish

@test
def begin_is_exclusive() -> Result[void, Error]:
    assert(try_begin(7), "first begin should succeed")
    assert(not try_begin(7), "second begin should fail")
    finish(7)
    return Ok()
```

---

## 17. Implementation Pipeline Overview

```
Source Files (via SourceLoader trait, 1 file = 1 module, .ath; std and host declaration files included)
  -> Lexer (logos raw tokens + manual INDENT/DEDENT filter, multiline string normalization,
            doc-comment attachment)
  -> Parser (hand-written Recursive Descent + Pratt -> AST with Spans; neutral
             index-or-instantiate nodes)
  -> Module & Symbol Resolver (two-pass, string interning via lasso, packages, labels,
                               index-or-instantiate resolution)
  -> Static Type Checker (types, never, readonly views, definite assignment, no shadowing,
                          exclusivity, traits and supertraits, async coloring, closure captures,
                          match exhaustiveness, public-signature visibility, unused Results)
  -> Bytecode Compiler (single generic bodies + type descriptors, defer/errdefer lowering ->
                        Chunk / Opcodes / Constant Pool / Position Table / Type, Decorator &
                        Docstring Metadata / Extern Table)
  -> Serialization (serde + postcard, .athc bundles)
  <-> Sandboxed Stack VM (heap-allocated task stacks + FIFO scheduler with unwinding cancellation,
                          slotmap heap with incremental mark & sweep + copy-on-write records,
                          fixed fuel cost model, seeded hashing, @extern registry, hot reload)
```

---

## 18. Out of Scope (v1)

- **No Function or Method Overloading:** Each name is unique within its scope (constructors use named `@constructor` identifiers). Arithmetic traits implemented for several right-hand types are the only exception.
- **No Operator Overloading Beyond the Prelude Traits:** Only `==` / `!=` (`Equatable`), ordering (`Comparable`), and `+`, `-`, `*`, `/`, unary `-` (`Add`, `Sub`, `Mul`, `Div`, `Neg`) can be customized. `%`, bitwise operators, and indexing cannot.
- **No Cyclic `comptime`, Inheritance, Supertraits, or Value Containment.**
- **No Serializable Task State:** Suspended coroutines cannot be saved and restored across processes (Section 13).
- **No Parallelism Inside a VM:** Tasks are cooperative and single-threaded; parallel workloads use independent `Vm` instances.
- **No Async Generators:** Asynchronous streams go through host `@extern async` functions (Section 13).
- **No f-String Format Specifiers** (`:.2f`): use `std.text` formatting functions.
- **No Readonly Generic Arguments** (`List[const T]`) except in `Option`, `Result`, `Weak`, and `Generator`.
- **No `where` Clauses:** a constraint that applies to one method only (`min()` requiring `T: Comparable` on `List[T]`) exists only in intrinsic declarations. `where` clauses are planned after v1.
- **No Generic Virtual Methods** and no generic type aliases.
- **No Shadowing, No Implicit Default Values, No Mutual Recursion of Nested Functions:** these are permanent design decisions, not deferred features.
- **No Raw Pointers or `unsafe` Blocks** (`unsafe` is reserved).