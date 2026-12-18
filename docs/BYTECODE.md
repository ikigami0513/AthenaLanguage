# Athena Bytecode Reference (`BYTECODE.md`) — format 1.0

This document specifies the compiled form of Athena programs: the `.athc` bundle, the `CompiledModule` structure, the value and execution model of the VM, every opcode with its operands, stack effect, fuel cost and traps, the lowering of language constructs that has observable effects, load-time verification, the compatibility rules between versions, and a textual assembly form used by tests and tools (Section 16). It complements `SPEC.md` v1.10 (the language) and `STDLIB.md` v1.4 (the standard library).

Everything in this document is **normative** unless marked as an implementation note. Two conforming VMs that load the same bundle with the same `VmConfig` and the same host responses must produce bit-identical results, consume the same fuel, and suspend at the same points (SPEC Section 15).

## Contents

1. Conventions
2. The `.athc` Bundle
3. The `CompiledModule`
4. Values and Heap Objects
5. Execution Model
6. Instruction Encoding
7. Opcode Reference
8. Fuel Cost Model
9. Memory Accounting
10. Lowering Rules
11. Type Descriptors and Witness Tables
12. Debug Information
13. Load-Time Verification
14. Hot Reload
15. Versioning and Compatibility
16. Textual Assembly Format (`.athasm`)

---

## 1. Conventions

- **Byte Order:** all fixed-width integers in bytecode are little-endian.
- **Integer Names:** `u8`, `u16`, `u32`, `i32`, `i64` are fixed-width; `f64` is an IEEE 754 binary64.
- **Indices:** every index into a table (constants, functions, types, locals) is zero-based.
- **Stack Notation:** `[a b → c]` means the instruction pops `b` (top) then `a`, and pushes `c`. `[… → …]` with names is informative; the verifier checks only stack heights and declared operand kinds.
- **Fuel:** "cost `n`" is the amount of fuel an instruction consumes. Costs are part of the format version (Section 15).

---

## 2. The `.athc` Bundle

`athena build` produces one `.athc` file per project. A bundle is the unit loaded by a VM.

### Layout

| Offset | Size | Field | Notes |
| :--- | :--- | :--- | :--- |
| 0 | 4 | Magic | ASCII `ATHC` |
| 4 | 2 | Format major | `1` for this document |
| 6 | 2 | Format minor | `0` for this document |
| 8 | 4 | Flags | bit 0: release build (asserts removed); bit 1: debug info present; other bits zero |
| 12 | 32 | Content hash | SHA-256 of every byte after offset 44 |
| 44 | variable | Payload | `BundlePayload`, serialized with `postcard` |

### `BundlePayload`

| Field | Type | Notes |
| :--- | :--- | :--- |
| `package` | `str` | Name from `athena.toml` |
| `version` | `str` | Package version |
| `compiler` | `str` | Compiler identification, informative only |
| `modules` | `List<CompiledModule>` | Sorted by module path (byte order), so the encoding is deterministic |
| `entry` | `Option<str>` | Module containing `main`, if any |
| `required_modules` | `List<str>` | `std` and host modules the bundle imports, sorted |
| `required_capabilities` | `List<str>` | Capabilities the bundle needs, sorted: those listed in `capabilities` of `athena.toml`, plus `std.reflect` if any module imports `std.reflect`. Only `std.reflect` and `std.reflect.private` exist in format 1.0 |

`postcard` encodes integers as variable-length (LEB128 for unsigned, zig-zag for signed), strings as length-prefixed UTF-8, and sequences as length-prefixed lists. The compiler must produce a canonical encoding: same sources, same compiler version, same flags → same bytes.

---

## 3. The `CompiledModule`

| Field | Type | Contents |
| :--- | :--- | :--- |
| `path` | `str` | Module path, e.g. `quests.herbs` |
| `version_id` | `[u8; 16]` | First 16 bytes of the SHA-256 of the module's source; identifies a module version for hot reload |
| `imports` | `List<Import>` | Module path and imported symbol names, in source order |
| `constants` | `List<Constant>` | Constant pool (Section 3.1) |
| `types` | `List<TypeDecl>` | Types declared by the module (Section 3.2) |
| `functions` | `List<Function>` | Functions, methods, constructors, lambdas, nested functions, generator and async bodies (Section 3.3) |
| `globals` | `List<Global>` | Module state: module `let` and `@static attr` (Section 3.4) |
| `externs` | `List<ExternDecl>` | Required `@extern` symbols with exact signatures (Section 3.5) |
| `exports` | `List<Export>` | Public symbols: name, kind, index |
| `decorators` | `List<DecoratorUse>` | Target (type, field, method, function) and decorator instance (a constant record) |
| `docstrings` | `List<Docstring>` | Target and text from `///` comments |
| `on_reload` | `List<u32>` | Function indices of `@on_reload` functions, in source order |
| `positions` | `PositionTable` | Section 12; present even in release builds |
| `tests` | `List<u32>` | Function indices of `@test` functions; always empty in a build produced by `athena build` |

### 3.1 Constant Pool

| Kind | Payload | Used by |
| :--- | :--- | :--- |
| `Int` | `i64` | Integers outside the `i16` range |
| `Float` | `f64` | All floats (bit pattern preserved) |
| `Str` | UTF-8 bytes | String literals, names, messages |
| `Record` | type index + constants of each field | `comptime` struct values, `Array` literals of constants, decorator instances |
| `Variant` | type index + discriminant + payload constants | `comptime` enum values |
| `TypeRef` | type reference (Section 11) | Operands of type tests, casts, generic instantiation |

String constants and constant records are immutable and never allocated on the heap; the VM shares them between all tasks.

### 3.2 Type Declarations

| Field | Contents |
| :--- | :--- |
| `name` | Unqualified name |
| `kind` | `Struct`, `Enum`, `Class`, `Trait`, `ExternClass`, `Alias` (aliases are erased; recorded only for reflection and tooling) |
| `generics` | Type parameters, their bounds, and `comptime` value parameters |
| `fields` | Ordered fields: name, type reference, visibility, `@public(get)` flag, default-value function index (or none), `@JsonName` / `@JsonSkip` and other decorators by index |
| `variants` | Enums only: name, **discriminant**, payload fields |
| `parent` | Classes only: parent type reference |
| `traits` | Implemented traits with type arguments, each with its witness table (Section 11) |
| `vtable` | Classes only: ordered virtual method slots → function indices (inherited slots first) |
| `flags` | `abstract`, `final`, `no_memberwise` |

### 3.3 Functions

| Field | Contents |
| :--- | :--- |
| `name` | Qualified within the module (`Grid.tile_at`, `on_talk_to_elder`, `<lambda 12>`) |
| `kind` | `Plain`, `Method`, `Constructor`, `Static`, `Lambda`, `Nested`, `Generator`, `Async`, `Test`, `OnReload`, `Default` (default-value thunk of a parameter or field) |
| `params` | Count of parameters, including the receiver and hidden type descriptors; for each: `let` flag, value / reference kind |
| `type_params` | Number of hidden descriptor parameters, placed first |
| `locals` | Number of local slots (parameters included) |
| `max_stack` | Maximum operand stack height, checked by the verifier |
| `returns` | `Void`, `Value`, `Result`, or `Option`; `Result` enables `errdefer` handling at return (Section 10.4) |
| `captures` | Lambdas and nested functions: number of captured values |
| `code` | Instruction bytes |
| `handlers` | Defer blocks: offset ranges and kind (`defer` / `errdefer`), Section 10.4 |

### 3.4 Globals

| Field | Contents |
| :--- | :--- |
| `name` | `active_count`, or `Goblin.spawned` for a `@static attr` |
| `type` | Type reference |
| `visibility` | `private` or `public_get` |
| `init` | A constant index, or `EmptyList`, `EmptyDict`, `EmptySet`, `None` (SPEC Section 4) |

### 3.5 Extern Declarations

Each entry gives the qualified path (`host.world.PlayerHandle.give_gold`), the full signature (parameter types, `let` flags, `async` flag, return type), and for generic extern classes the number of descriptor parameters. The VM resolves every entry against its registry at load time (Section 13) and stores the resolved native pointer in a per-VM table; the bytecode refers to entries by index only.

---

## 4. Values and Heap Objects

### 4.1 The `Value` Type

Every stack slot, local, field, element, and capture holds one `Value`:

| Tag | Payload | Notes |
| :--- | :--- | :--- |
| `Void` | — | The unit value |
| `Bool` | `bool` | |
| `Int` | `i64` | |
| `Float` | `f64` | `NaN` payloads are canonicalized on every float operation result, so they are not observable |
| `Char` | Unicode scalar | |
| `Str` | constant index or heap key | Immutable |
| `Unit` | type index + discriminant | Unit-only enum values and unit variants, unboxed |
| `Record` | heap key | `struct`, tuple, `Array`, `Range`, payload enum values; copy-on-write (Section 4.3) |
| `Ref` | heap key | Class instances, `List`, `Dict`, `Set`, `Cell`, `Weak`, `Task`, `Generator`, closures, `Bytes`, `Deque`, `Heap` |
| `Extern` | host table index + generation | `@extern class` handles |
| `Uninit` | — | Fields of an object under construction and unassigned locals; reading one is impossible in verified bytecode |

`Option` and `Result` are payload enums with fixed discriminants (`None = 0`, `Some = 1`, `Ok = 0`, `Err = 1`) and are represented as `Record` values, except `None`, which is `Unit`.

### 4.2 Heap

The heap is a `slotmap` arena of objects addressed by generational keys. Every object starts with a header:

| Field | Contents |
| :--- | :--- |
| `type` | Runtime type identifier (module version + type index + descriptor key for generic instances) |
| `color` | Tri-color GC mark |
| `share_count` | Records only: number of `Value`s referring to the record, for copy-on-write |
| `identity` | Class instances only: identity number, `u64`, assigned from a per-VM counter starting at 1 and never reused (SPEC Section 8, Hash Algorithm) |
| `version` | `List`, `Dict`, `Set`, `Deque`: structural version counter (Section 10.6) |

### 4.3 Copy-on-Write Records

Copying a `Record` value copies its key and increments `share_count`. Before any write into a record (`SetField`, `IndexSet` on an `Array`, a `let self` call on a struct), the VM checks `share_count`: if it is greater than 1, the record is cloned shallowly first (fields are copied as `Value`s, so nested records are shared and cloned lazily in turn), the count of the original is decremented, and the write goes to the clone. `share_count` is decremented when a slot holding the key is overwritten or a frame holding it ends. It never frees memory; only the GC does (SPEC Section 8).

### 4.4 Garbage Collection Interface

Incremental tri-color mark and sweep. Every store of a `Ref`, `Record`, or `Str` (heap) value into a field, element, capture, global, or cell executes a Dijkstra write barrier: if the container is black and the stored object is white, the stored object is greyed. Roots are listed in SPEC Section 8. GC work is triggered between instructions, never inside one, and costs no fuel (Section 8): fuel consumption is independent of GC timing.

---

## 5. Execution Model

### 5.1 Tasks and Frames

- Every task owns a **heap-allocated stack** of frames. Script-to-script calls push a frame on that stack and never recurse on the Rust stack.
- A frame holds: function reference (module version + index), instruction pointer, base of its operand stack region, `locals` slots, captured values (for lambdas), and its **defer stack** (Section 10.4).
- `max_stack` of every function is known, so the operand stack region of a frame is reserved at call time; exceeding the task's frame limit raises `StackOverflow`.
- A generator owns a single frame, suspended and resumed by `GenNext` / `Yield`.

### 5.2 Calling Convention

Arguments are pushed left to right after evaluation. For a method, the receiver is argument 0. For a generic function or method, the hidden type descriptors come first, then the receiver, then the declared parameters. Default values of omitted arguments are computed by the caller by calling the parameter's `Default` thunk, after all explicit arguments are evaluated (SPEC Section 6). The callee's parameters occupy its first local slots.

### 5.3 Safepoints

A **safepoint** is a point where the task may be suspended without breaking an instruction: the entry of every call instruction (`Call*`, `Spawn*`, `CallExtern`), every `LoopBack`, and every `Yield`. Fuel exhaustion under `FuelPolicy::Yield` suspends the task at the next safepoint; under `FuelPolicy::Trap` it raises `FuelExhausted` at the instruction that runs out.

### 5.4 Suspension

A task suspends only inside `CallExtern` of an `async` extern (returning a ticket to the host), inside the scheduler-provided async intrinsics (`sleep`, `yield_now`, `join`, `race`, `all`, `with_timeout`), or at a safepoint on fuel exhaustion. An `await` in source code is the call itself: because coroutines are stackful, awaiting an async script function is a plain `Call`, and suspension happens deeper in the stack.

---

## 6. Instruction Encoding

An instruction is one opcode byte followed by its operands, with a fixed length for each opcode, except `JumpTable` (length given by its count operand) and `Ext`.

| Operand kind | Size | Meaning |
| :--- | :--- | :--- |
| `u8`, `u16`, `u32` | 1, 2, 4 | Unsigned immediates and table indices |
| `i16` | 2 | Small signed integer |
| `i32` | 4 | Signed jump offset, relative to the address of the **next** instruction |
| `i64`, `f64` | 8 | Inline integer or float |

Instructions are not aligned. A jump offset must land on the first byte of an instruction of the same function (checked at load).

---

## 7. Opcode Reference

Columns: **Op** (hexadecimal), **Mnemonic**, **Operands**, **Stack**, **Cost** (fuel), **Traps**. A cost written `C(x)` refers to a formula of Section 8.

### 7.1 Stack, Locals, and Globals

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 00 | `Nop` | — | `[→]` | 1 | — |
| 01 | `Pop` | — | `[a →]` | 1 | — |
| 02 | `Dup` | — | `[a → a a]` | 1 | — |
| 03 | `Swap` | — | `[a b → b a]` | 1 | — |
| 04 | `LoadLocal` | `u16` slot | `[→ v]` | 1 | — |
| 05 | `StoreLocal` | `u16` slot | `[v →]` | 1 | — |
| 06 | `LoadGlobal` | `u16` global | `[→ v]` | 1 | — |
| 07 | `StoreGlobal` | `u16` global | `[v →]` | 1 | — |
| 08 | `LoadForeignGlobal` | `u16` import, `u16` global | `[→ v]` | 2 | — |
| 09 | `LoadExternConst` | `u16` extern | `[→ v]` | 1 | — |
| 0A | `LoadCapture` | `u16` capture | `[→ v]` | 1 | `StaleHandle` (weak `self` collected; see 10.8) |

`LoadForeignGlobal` reads a `@public(get)` global of another module; there is no foreign store.

### 7.2 Constants

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 10 | `PushVoid` | — | `[→ void]` | 1 | — |
| 11 | `PushTrue` | — | `[→ true]` | 1 | — |
| 12 | `PushFalse` | — | `[→ false]` | 1 | — |
| 13 | `PushSmallInt` | `i16` | `[→ int]` | 1 | — |
| 14 | `PushInt` | `i64` | `[→ int]` | 1 | — |
| 15 | `PushFloat` | `f64` | `[→ float]` | 1 | — |
| 16 | `PushChar` | `u32` | `[→ char]` | 1 | — |
| 17 | `PushConst` | `u32` constant | `[→ v]` | 1 | — |
| 18 | `PushNone` | — | `[→ None]` | 1 | — |
| 19 | `PushUnit` | `u32` type, `i64` discriminant | `[→ unit]` | 1 | — |

### 7.3 Integer Arithmetic

All integer operations follow SPEC Section 0 (checked arithmetic, truncating division, sign of the dividend for `%`).

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 20 | `IAdd` | — | `[a b → a+b]` | 1 | `IntegerOverflow` |
| 21 | `ISub` | — | `[a b → a-b]` | 1 | `IntegerOverflow` |
| 22 | `IMul` | — | `[a b → a*b]` | 1 | `IntegerOverflow` |
| 23 | `IDiv` | — | `[a b → a/b]` | 1 | `DivisionByZero`, `IntegerOverflow` |
| 24 | `IRem` | — | `[a b → a%b]` | 1 | `DivisionByZero`, `IntegerOverflow` |
| 25 | `INeg` | — | `[a → -a]` | 1 | `IntegerOverflow` |
| 26 | `IAnd` | — | `[a b → a&b]` | 1 | — |
| 27 | `IOr` | — | `[a b → a\|b]` | 1 | — |
| 28 | `IXor` | — | `[a b → a^b]` | 1 | — |
| 29 | `INot` | — | `[a → ~a]` | 1 | — |
| 2A | `IShl` | — | `[a n → a<<n]` | 1 | `InvalidShift` |
| 2B | `IShr` | — | `[a n → a>>n]` | 1 | `InvalidShift` |
| 2C | `IntOp` | `u8` operation | depends | 1, or 2 for `pow` | as listed |

`IntOp` operations: `0` `lshr`, `1` `wrapping_add`, `2` `wrapping_sub`, `3` `wrapping_mul`, `4` `wrapping_neg`, `5` `wrapping_shl`, `6` `checked_add`, `7` `checked_sub`, `8` `checked_mul`, `9` `checked_div`, `10` `checked_shl`, `11` `saturating_add`, `12` `saturating_sub`, `13` `saturating_mul`, `14` `abs`, `15` `pow`, `16` `min`, `17` `max`, `18` `clamp` (three operands), `19` `signum`, `20` `count_ones`, `21` `leading_zeros`, `22` `trailing_zeros`, `23` `div_euclid`, `24` `rem_euclid`. Unary operations pop one operand, `clamp` pops three, the others pop two. `checked_*` push an `Option`. `abs`, `pow`, and the Euclidean operations trap as specified in SPEC Section 0; `clamp` traps with `InvalidArgument` if `lo > hi`. Codes 25 to 255 are reserved.

### 7.4 Float Arithmetic

Every float result is canonicalized: any `NaN` becomes the single quiet `NaN` with a zero payload.

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 40 | `FAdd` | — | `[a b → a+b]` | 1 | — |
| 41 | `FSub` | — | `[a b → a-b]` | 1 | — |
| 42 | `FMul` | — | `[a b → a*b]` | 1 | — |
| 43 | `FDiv` | — | `[a b → a/b]` | 1 | — |
| 44 | `FRem` | — | `[a b → fmod(a,b)]` | 1 | — |
| 45 | `FNeg` | — | `[a → -a]` | 1 | — |
| 46 | `FloatOp` | `u8` operation | depends | 2 | as listed |

`FloatOp` operations: `0` `abs`, `1` `signum`, `2` `floor`, `3` `ceil`, `4` `trunc`, `5` `fract`, `6` `round`, `7` `round_even`, `8` `sqrt`, `9` `min` (total order), `10` `max` (total order), `11` `clamp` (traps `InvalidArgument` if `lo > hi` or a bound is `NaN`), `12` `lerp`, `13` `is_nan`, `14` `is_infinite`, `15` `is_finite`. Other codes are reserved. `sqrt` uses the correctly rounded IEEE operation. Transcendental functions are `std.math` externs (Section 8.4).

### 7.5 Comparison and Equality

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 50–55 | `IEq`, `INe`, `ILt`, `ILe`, `IGt`, `IGe` | — | `[a b → bool]` | 1 | — |
| 56–5B | `FEq`, `FNe`, `FLt`, `FLe`, `FGt`, `FGe` | — | `[a b → bool]` | 1 | — |
| 5C | `PrimCompare` | — | `[a b → Ordering]` | 1 | — |
| 5D | `Equals` | `u32` type ref | `[a b → bool]` | `C(eq)` | — |
| 5E | `BoolNot` | — | `[a → !a]` | 1 | — |
| 5F | `CharCmp` | `u8` relation | `[a b → bool]` | 1 | — |

- `FEq` … `FGe` follow IEEE 754. `PrimCompare` on `int`, `char`, `bool`, `str` compares naturally; on `float` it uses the IEEE total order.
- `Equals` implements `==` on composite types (SPEC Section 8): structural for records and unit values, content for `List` / `Dict` / `Set`, identity for classes, closures, `Cell`, and handles, and a call to `equals` when the type implements `Equatable` (the call is charged as a call). `!=` is `Equals` followed by `BoolNot`.
- Comparison of user types through `Comparable` is a call to `compare` (Section 10.2).

### 7.6 Conversions and Type Tests

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 60 | `IntToFloat` | — | `[i → f]` | 1 | — |
| 61 | `FloatToInt` | — | `[f → i]` | 1 | `InvalidFloatToIntCast` |
| 62 | `CharToInt` | — | `[c → i]` | 1 | — |
| 63 | `BoolToInt` | — | `[b → i]` | 1 | — |
| 64 | `Discriminant` | — | `[e → i]` | 1 | — |
| 65 | `IsType` | `u32` type ref | `[v → bool]` | 2 | — |
| 66 | `AsType` | `u32` type ref | `[v → Option]` | 2 | — |
| 67 | `CharFromInt` | — | `[i → Option]` | 1 | — |
| 68 | `CharOffset` | — | `[c n → Option]` | 1 | — |

`IsType` and `AsType` accept a class, struct, enum, or trait reference. For a trait, they consult the trait list of the dynamic type (SPEC Section 0). `Discriminant` serves `as int` on unit-only enums and `discriminant()` on payload enums. Upcasts and trait views produce no instruction.

### 7.7 Control Flow

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 70 | `Jump` | `i32` | `[→]` | 1 | — |
| 71 | `JumpIfFalse` | `i32` | `[b →]` | 1 | — |
| 72 | `JumpIfTrue` | `i32` | `[b →]` | 1 | — |
| 73 | `LoopBack` | `i32` (negative) | `[→]` | 1 | `FuelExhausted`; safepoint |
| 74 | `JumpTable` | `u16` n, `i64` base, n × `i32`, `i32` default | `[i →]` | 2 | — |
| 75 | `Return` | — | `[v →]` | 1 | — (runs pending defers, 10.4) |
| 76 | `ReturnVoid` | — | `[→]` | 1 | — (runs pending defers) |
| 77 | `ExitScope` | `u16` depth | `[→]` | 1 | — (runs defers of deeper scopes) |

Every backward jump must be a `LoopBack`; a `Jump` with a negative offset is rejected by the verifier, so every loop iteration passes a safepoint. `JumpTable` jumps to entry `i - base` if it is in range, otherwise to `default`; it serves `match` on integers, characters, and discriminants.

### 7.8 Calls

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 80 | `Call` | `u32` function, `u8` argc | `[args → r]` | 3 | `StackOverflow`, `MissingSymbol` |
| 81 | `CallForeign` | `u16` import, `u32` symbol, `u8` argc | `[args → r]` | 3 | `StackOverflow`, `MissingSymbol` |
| 82 | `CallVirtual` | `u16` vtable slot, `u8` argc | `[recv args → r]` | 4 | `StackOverflow` |
| 83 | `CallWitness` | `u16` descriptor local, `u16` trait, `u16` method, `u8` argc | `[args → r]` | 4 | `StackOverflow` |
| 84 | `CallTrait` | `u32` trait ref, `u16` method, `u8` argc | `[recv args → r]` | 5 | `StackOverflow` |
| 85 | `CallValue` | `u8` argc | `[f args → r]` | 4 | `StackOverflow` |
| 86 | `CallExtern` | `u32` extern, `u8` argc, `u32` readonly mask | `[args → r]` | `C(extern)` | host-defined, `StaleHandle`, `SuspendAcrossHostBoundary` |
| 87 | `CallBuiltin` | `u16` builtin, `u8` argc | `[args → r]` | `C(builtin)` | per builtin |
| 88 | `CallInout` | `u32` function, `u8` argc, `u8` n | `[args → r w1 … wn]` | 3 | as `Call` |
| 89 | `CheckExclusive` | `u8` n | `[p1 … pn → p1 … pn]` | 1 + n | `ExclusivityViolation` |
| 8A | `CallDefault` | `u32` default thunk, `u8` argc | `[earlier args → v]` | 3 | as `Call` |

- `CallInout` calls a synchronous function with `let` parameters of a synchronous function (SPEC Section 8). On normal return the callee leaves its result and then the final values of its `n` `let` parameters, in parameter order; the caller stores them back into the places, left to right. On a trap, nothing is returned and nothing is written back.
- `CheckExclusive` receives `n` place descriptors `(container, key)` built by the caller for `let` arguments that differ only by dynamic indices, and traps if two are equal.
- `CallExtern`'s readonly mask has bit `k` set when argument `k` is passed through a readonly path; the VM hands such arguments to Rust as `ConstRef<T>`.
- `CallBuiltin` covers the methods of primitives, `str`, `List`, `Dict`, `Set`, `Array`, `Slice`, `Range`, `Option`, `Result`, `Cell`, `Weak`, and `Task`, plus `print`. Its table is part of the format (Section 8.3).

### 7.9 Records, Objects, and Strings

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 90 | `NewRecord` | `u32` type ref, `u16` n | `[f1 … fn → rec]` | `C(alloc)` | `OutOfMemory` |
| 91 | `NewObject` | `u32` type ref | `[→ obj]` | `C(alloc)` | `OutOfMemory` |
| 92 | `GetField` | `u16` field | `[r → v]` | 1 | — |
| 93 | `SetField` | `u16` field | `[r v →]` | 1, +`C(cow)` if shared | `OutOfMemory` |
| 94 | `Clone` | — | `[v → copy]` | `C(clone)` | `OutOfMemory` |
| 95 | `StrConcat` | — | `[a b → a+b]` | `C(str)` | `OutOfMemory` |
| 96 | `StrBuild` | `u16` n | `[s1 … sn → s]` | `C(str)` | `OutOfMemory` |
| 97 | `ToStr` | `u32` type ref | `[v → s]` | `C(fmt)` | — |

`NewObject` creates a class instance with every field set to `Uninit`; the constructor and the field-default thunks fill it (Section 10.1). `ToStr` formats primitives with the deterministic rules of SPEC Section 15 and calls `to_str` for `Printable` user types. f-strings are lowered to `ToStr` per expression followed by one `StrBuild`.

### 7.10 Collections and Ranges

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| A0 | `NewList` | `u32` type ref, `u16` n | `[e1 … en → list]` | `C(alloc)` + n | `OutOfMemory` |
| A1 | `NewDict` | `u32` type ref, `u16` n | `[k1 v1 … → dict]` | `C(alloc)` + 3n | `OutOfMemory` |
| A2 | `NewSet` | `u32` type ref, `u16` n | `[e1 … en → set]` | `C(alloc)` + 3n | `OutOfMemory` |
| A3 | `Index` | — | `[c k → v]` | 1 (List, Array, Slice), `C(hash)` (Dict) | `IndexOutOfBounds`, `MissingKey`, `SliceInvalidated`, `InvalidUtf8Boundary` |
| A4 | `IndexSet` | — | `[c k v →]` | as `Index`, +`C(cow)` | `IndexOutOfBounds`, `SliceInvalidated` |
| A5 | `MakeSlice` | — | `[c range → slice]` | 2 | `IndexOutOfBounds`, `InvalidArgument`, `InvalidUtf8Boundary` (on `str`, returns a new `str`) |
| A6 | `SliceAll` | — | `[c → slice]` | 1 | — |
| A7 | `MakeRange` | `u8` inclusive | `[a b → range]` | 1 | — |

`IndexSet` on a `Dict` inserts or replaces. A compound assignment on a dictionary entry is lowered to `Index` (which traps on a missing key), the operation, then `IndexSet`.

### 7.11 Enums, Option, Result, and Patterns

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| B0 | `MakeVariant` | `u32` type ref, `i64` discriminant, `u8` n | `[p1 … pn → e]` | `C(alloc)` if n > 0, else 1 | `OutOfMemory` |
| B1 | `TestVariant` | `i64` discriminant | `[e → e bool]` | 1 | — |
| B2 | `GetPayload` | `u8` index | `[e → v]` | 1 | — |
| B3 | `MakeSome` | — | `[v → Some(v)]` | 1 | — |
| B4 | `MakeOk` | — | `[v → Ok(v)]` | 1 | — |
| B5 | `MakeErr` | — | `[v → Err(v)]` | 1 | — |
| B6 | `TryPropagate` | `u8` mode, `u32` conversion | `[x → v]` or return | 2 | — |
| B7 | `UnwrapElse` | `i32` | `[x → v]` or jump with `[→ err]` | 1 | — |
| B8 | `FromInt` | `u32` type ref | `[i → Option]` | 2 | — |

- `TryPropagate` mode `0` is `Result`, mode `1` is `Option`. On `Ok(v)` / `Some(v)` it leaves `v`. On `Err(e)` it converts `e` with the conversion function (`0` = none; otherwise the index of a `from_value` function, or an upcast marker) and returns `Err(e')` from the current function, running defers as an error exit (Section 10.4). On `None` it returns `None`, as a normal exit.
- `UnwrapElse` serves `catch` and `else`: on `Ok(v)` / `Some(v)` it leaves `v` and continues; on `Err(e)` it jumps with `e` on the stack; on `None` it jumps with nothing pushed.
- Patterns are lowered to `TestVariant`, `GetPayload`, comparisons, and jumps. A `match` on discriminants with many arms uses `Discriminant` then `JumpTable`.

### 7.12 Closures, Cells, Weak References, and Iteration

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| C0 | `MakeClosure` | `u32` function, `u8` n, `u8` flags | `[c1 … cn → fn]` | `C(alloc)` + n | `OutOfMemory` |
| C1 | `MakeWeak` | `u8` readonly | `[obj → weak]` | `C(alloc)` | `OutOfMemory` |
| C2 | `IterInit` | `u32` type ref | `[c → it]` | 2 | — |
| C3 | `IterNext` | `i32` | `[it → it v]` or jump `[it →]` | 1 | `ConcurrentModification` |
| C4 | `IterEnd` | — | `[it →]` | 1 | — |

- `MakeClosure` flag bit 0 marks a weak capture of `self` (`fn[weak self]`): capture 0 is stored as a weak reference.
- `IterInit` creates an iterator for built-in collections (recording the structural version, Section 10.6), for ranges (a counter), or for generators. A user `Iterable` is lowered to a call of `iter()` followed by `IterInit` on the returned generator.
- `MakeWeak` with `readonly = 1` produces a `Weak[const T]`; its `get()` is typed accordingly by the compiler.

### 7.13 Defer, Errors, and Traps

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| D0 | `PushDefer` | `u16` handler, `u16` depth | `[→]` | 1 | — |
| D1 | `PushErrDefer` | `u16` handler, `u16` depth | `[→]` | 1 | — |
| D2 | `EndDefer` | — | `[→]` | 1 | — |
| D3 | `Trap` | `u16` kind, `u32` message constant | — | 0 | the given trap |
| D4 | `Assert` | `u32` message constant | `[b →]` | 1 | `AssertionFailed` |
| D5 | `Unreachable` | `u32` message constant | — | 0 | `Unreachable` |

`PushDefer` and `PushErrDefer` register the defer block `handler` (Section 3.3) for the scope at `depth`. Release builds contain no `Assert`: the compiler emits nothing for an `assert` call, and its condition is not evaluated (SPEC Section 0).

### 7.14 Tasks and Generators

| Op | Mnemonic | Operands | Stack | Cost | Traps |
| :--- | :--- | :--- | :--- | :--- | :--- |
| E0 | `Spawn` | `u32` function, `u8` argc | `[args → task]` | 10 | `OutOfMemory`; safepoint |
| E1 | `SpawnValue` | `u8` argc | `[f args → task]` | 10 | `OutOfMemory`; safepoint |
| E2 | `CallGenerator` | `u32` function, `u8` argc | `[args → gen]` | `C(alloc)` | `OutOfMemory` |
| E3 | `Yield` | — | `[v →]` | 1 | safepoint |
| E4 | `GenNext` | — | `[gen → Option]` | 2 | — |

`Spawn` creates the task, enqueues it at the end of the FIFO queue, and does not run it (SPEC Section 13).

### 7.15 Reserved

| Op | Mnemonic | Notes |
| :--- | :--- | :--- |
| FF | `Ext` | Followed by a `u16` extended opcode; no extended opcode is defined in format 1.0 |

Every opcode value not listed in this section is invalid in format 1.0, and a bundle that contains one is rejected at load.

---

## 8. Fuel Cost Model

The costs in Section 7 and in this section are fixed for format 1.x (Section 15).

### 8.1 Formulas

| Name | Cost |
| :--- | :--- |
| `C(alloc)` | `2 + ceil(bytes / 64)`, with `bytes` the estimated size of the new object (Section 9) |
| `C(cow)` | `C(alloc)` of the cloned record, paid only when the record is shared |
| `C(clone)` | `2 + number of values copied` (deep copy, `Cloneable`), plus calls to user `clone` methods |
| `C(eq)` | `1 + number of element or field comparisons`, plus calls to user `equals` |
| `C(hash)` | `3 + ceil(key bytes / 16)` for strings, `3` otherwise, plus calls to user `hash` |
| `C(str)` | `1 + ceil(result bytes / 16)` |
| `C(fmt)` | `2 + ceil(result bytes / 16)`, plus the call to `to_str` for user types |
| `C(extern)` | `10 + cost declared by the host when it registers the extern` (the declared cost is part of the host's API contract) |
| `C(builtin)` | Section 8.3 |

### 8.2 Calls Made by the VM

When the VM calls script code on behalf of an instruction or a builtin (a user `compare` during `sort`, `hash` during a `Dict` insertion, a `to_str` during formatting, a witness call from a generic `@extern` class), the call costs what a `CallWitness` costs (4) plus the instructions it executes. Host-to-script calls through `vm.call` are charged the same way.

### 8.3 Builtin Costs

Let `n` be the length of the receiver and `m` the length of the argument.

| Builtin family | Cost |
| :--- | :--- |
| Constant-time accessors (`len`, `is_empty`, `get` on `List` / `Array` / `Slice`, `first`, `last`, `pop`, `push` without growth, `Cell.get` / `set`, `Weak.get`, `Task.is_done`, `Range` methods) | 2 |
| `push` / `insert` that grows the buffer | 2 + `C(alloc)` of the new buffer |
| Hash operations (`Dict.get` / `insert` / `remove` / `contains_key`, `Set.insert` / `remove` / `contains`) | `C(hash)` |
| Linear operations (`contains`, `index_of`, `find`, `any`, `all`, `filter`, `map`, `reverse`, `extend`, `clear`, `to_list`, `join`, `min`, `max`, string search and transformation) | 2 + n (or 2 + n + m), plus user calls for callbacks |
| `sort`, `sort_by` | 2 + c, with c the number of comparisons performed by the normative algorithm below, plus user calls |
| Set algebra (`union`, `intersection`, `difference`) | 2 + 3 × (n + m) |
| `print` | `C(fmt)` + 5 |

**Normative sort:** `sort` and `sort_by` use a stable bottom-up merge sort with runs of 1, merging adjacent runs left to right and taking the left element when the comparison returns `Equal` or `Less`. Fixing the algorithm fixes the number and order of comparisons, hence the fuel and the order of user callbacks.

### 8.4 Standard Library Externs

`std` functions declared `@extern` in `STDLIB.md` have fixed declared costs that are part of format 1.x:

| Functions | Declared cost |
| :--- | :--- |
| `std.math`: `sqrt`, `cbrt`, `hypot`, `exp`, `ln`, `log2`, `log10`, `pow`, `powi` | 4 |
| `std.math`: trigonometric and hyperbolic functions | 6 |
| `std.random.Rng`: each draw | 2; `shuffle`: 2 + 2n; `weighted_index`: 2 + n |
| `std.text`: formatting and padding | 2 + ceil(result bytes / 16); `wrap`: 2 + ceil(input bytes / 8) |
| `std.bytes.Bytes`: reads and writes | 2; `extend`, `copy_range`, `to_hex`, `to_list`, `crc32`, `to_str`: 2 + ceil(bytes / 16) |
| `std.hash`: `fnv1a`, `fnv1a_str` | 2 + ceil(bytes / 16) |
| `std.json`: `parse`, `stringify` | 4 + ceil(bytes / 8); `encode`, `decode`: 4 + 4 × number of values visited, plus user calls |
| `std.collections`: `Deque` and `Heap` operations | 2, or 2 + n for linear operations, plus `compare` calls for `Heap` |
| `std.time`, `std.env`, `std.io`, `std.fs` | 10 |

Each extern call adds the base 10 of `C(extern)`.

### 8.5 What Costs Nothing

GC work, copy-on-write bookkeeping other than `C(cow)`, write barriers, defer bookkeeping beyond `PushDefer`, trap delivery, and the scheduler's own work cost no fuel. They never affect script-visible behavior.

---

## 9. Memory Accounting

The heap limit (SPEC Section 8) is enforced on **estimated bytes**, computed with fixed formulas so that every VM raises `OutOfMemory` at the same allocation:

| Object | Estimated bytes |
| :--- | :--- |
| Any object header | 16 |
| Record (`struct`, tuple, `Array`, payload variant) | 16 + 8 × fields |
| Class instance | 16 + 8 × fields |
| Heap string | 24 + byte length |
| `List`, `Deque` | 32 + 8 × capacity |
| `Dict` | 48 + 24 × capacity |
| `Set` | 48 + 16 × capacity |
| Closure | 24 + 8 × captures |
| `Cell`, `Weak` | 24 |
| `Task` | 256 + 64 × frames + 8 × stack slots in use |
| Generator | 128 + 8 × frame slots |
| `Bytes` | 32 + capacity |

**Normative growth:** a `List`, `Deque`, `Dict`, or `Set` that must grow doubles its capacity, starting from 4. `with_capacity(n)` sets the capacity to exactly `n`. Capacities never shrink automatically.

An allocation that would exceed the limit triggers a full collection; if the estimate still exceeds the limit afterwards, the instruction raises `OutOfMemory`. Because the collection itself is unobservable, the outcome depends only on the live estimated bytes, which are deterministic.

---

## 10. Lowering Rules

These rules fix observable behavior: evaluation order, fuel, and defer execution. A compiler may produce different instruction sequences only if every observable effect (results, traps, fuel, suspension points, user calls and their order) is identical.

### 10.1 Construction

- **Classes:** `NewObject`, then each field default thunk in declaration order (`CallDefault`), then the constructor body, which receives the object as argument 0.
- **Structs:** the memberwise constructor evaluates the named arguments in call-site order, then the defaults of omitted fields in declaration order, then `NewRecord` in declaration order. A named `@constructor` of a struct starts from a record whose fields with defaults are initialized and others are `Uninit`.
- **`comptime` records:** emitted as `PushConst` of a `Record` constant; no allocation.

### 10.2 Operators on User Types

`a + b` on a user type is a call to `add` of the selected implementation: `Call` for structs, enums, and `@final` classes; `CallVirtual` for other classes; `CallWitness` in generic code. `a += b` is a call to `add_assign` with `a` as the `let self` receiver (Section 10.3). `<`, `<=`, `>`, `>=` on user types call `compare` and test the resulting `Ordering`.

### 10.3 Places and `let` Arguments

- A `let self` call on a value-type receiver stored in a place (local, field, element) is a `CallInout` with the receiver as the single write-back, stored back into the place.
- `for let` over a `List`, `Array`, or `Slice` keeps the index in a hidden local; every modification of the binding is lowered to the modification followed by `IndexSet(collection, index, binding)`, so the element is written before the next instruction that could observe it. Over a user `IterableMut`, the write is a call to `slot_set`.
- A `let` argument of reference type to an `async` function, a hook, or `Spawn` is passed as a plain handle, with no write-back.

### 10.4 Defer and `errdefer`

- On entering a `defer` or `errdefer` statement, the compiler emits `PushDefer` / `PushErrDefer` with the scope depth. The block body is a handler region of the function that ends with `EndDefer`.
- On leaving a scope normally (end of block, `break`, `continue`), `ExitScope` runs the `defer` handlers registered at deeper depth, in reverse order of registration, and discards the `errdefer` handlers of those scopes.
- On `Return`, `ReturnVoid`, or `TryPropagate` that returns: if the function's `returns` kind is `Result` and the returned value is `Err`, every pending handler runs (both kinds), in reverse order of registration; otherwise only `defer` handlers run. A `None` returned by an `Option` function is a normal exit (SPEC Section 3).
- On task cancellation, every pending handler of every frame runs, innermost frame first, in reverse order of registration, as an error exit. The VM emits `VmEvent::TicketCancelled` before unwinding if the task was suspended in an extern.
- On a trap, no handler runs.
- Handlers execute ordinary instructions and are charged ordinary fuel.

### 10.5 Async, Tasks, and Callbacks

- Calling an async function from async code is `Call`; `spawn f(args)` is `Spawn`.
- `task.on_done(f)` is a `CallBuiltin`; callbacks run in registration order, in the scheduler pass where the task ends, before any `join()` caller resumes, and are charged to that pass's fuel.
- `with_timeout`, `race`, `all`, `sleep`, `yield_now`, and `join` are builtins that suspend the calling task.

### 10.6 Concurrent Modification

`List`, `Dict`, `Set`, and `Deque` increment their `version` on every structural change (`push`, `pop`, `insert`, `remove`, `clear`, growth). `IterInit` records the version; `IterNext` compares it and raises `ConcurrentModification` on mismatch. `IndexSet` on an existing index or key is not a structural change.

### 10.7 Slices

A slice value holds `(target, start, len, readonly)`. `Index` and `IndexSet` on a slice over a `List` check `start + len <= target.len()` and raise `SliceInvalidated` otherwise.

### 10.8 Weak Captures

A closure created with the weak-`self` flag checks capture 0 on entry: if the target was collected, the call returns `void` immediately (cost: the call only). `LoadCapture` of a collected weak capture is never executed in verified bytecode, because the entry check comes first; the `StaleHandle` trap in Section 7.1 is a defensive check.

### 10.9 Tests and Release Builds

`athena build` omits `@test` functions, the functions used only by them, imports used only by them, mock modules, and (with `--release`) every `Assert`. The `tests` list of every module is empty in such bundles.

---

## 11. Type Descriptors and Witness Tables

### 11.1 Type References

A type reference (constant `TypeRef`) is one of: a primitive tag; a module-local type index; an imported type (import index + name); a generic instance (base reference + argument references, including `comptime` values); a `const` or `self` qualified reference (erased at runtime except for `MakeWeak` and extern readonly masks); a function type; a tuple type.

### 11.2 Descriptors

At runtime, a generic instance is identified by a **descriptor**: the resolved runtime type identifier, the witness tables of its trait bounds, and its `comptime` value parameters. Descriptors are interned per VM, so two equal instantiations share one descriptor and one identity. Generic functions receive descriptors as hidden leading arguments; generic objects store them in their header type field.

### 11.3 Witness Tables

A witness table lists, for one type and one trait (with its type arguments), the function indices implementing each trait method in declaration order, including inherited default methods. `CallWitness` indexes it through a descriptor; `CallTrait` finds it from the dynamic type of a trait-typed value. For generic `@extern` classes, the host reaches the same tables through `vm.call_witness` (SPEC Section 15).

---

## 12. Debug Information

### 12.1 Position Table

For every function, a sorted list of `(code offset, line, column)` entries, compressed as deltas (`postcard` varints). The entry with the greatest offset not exceeding an instruction's offset gives its source position. Line and column are 1-based, columns count Unicode scalars. The table is mandatory, release builds included, so that traps always carry positions.

### 12.2 Stack Traces

A trap captures, for each frame of the task from innermost to outermost: module path, function name, line, and column. Generator frames and the frames of the host re-entrancy chain are included, marked as such.

### 12.3 Local Names (Debug Builds)

When flag bit 1 is set, each function also carries the names and live ranges of its locals, for debuggers (the planned DAP server). Release builds omit them; they never affect execution.

---

## 13. Load-Time Verification

A VM must never crash, read out of bounds, or corrupt its heap because of a malformed bundle. Loading performs, in this order:

1. **Container checks:** magic, supported format version (Section 15), content hash, canonical `postcard` decoding, and the structural limits of `SECURITY.md` Section 3.3. Decoding checks every length against the bytes remaining before allocating, so it never allocates more than a constant factor of the bundle's size.
2. **Structural checks:** every index (constant, type, function, global, extern, import, field, vtable slot, handler) is in range; every jump lands on an instruction boundary of its function; every backward jump is a `LoopBack`; opcodes and operation codes are defined.
3. **Stack checks:** an abstract interpretation of each function computes the stack height at every instruction; heights must agree at join points, never go below the frame base, and never exceed `max_stack`.
4. **Initialization checks:** every local slot is written before it is read on every path (definite assignment); a `Uninit` field can only be read through the verified construction sequence.
5. **Extern and capability checks:** every extern entry resolves to a registered native function with an identical signature; every required module is registered by the host; every name in `required_capabilities` is a capability the VM grants (`E7504`). An unknown capability name is rejected the same way.
6. **Type tag discipline:** instructions with typed operands (`IAdd`, `FAdd`, `GetField`, …) check the tags of their inputs at runtime unless the verifier has proven them; a mismatch, possible only in a malformed bundle, raises a dedicated internal trap reported to the host as `VmTrap::InvalidArgument` with message `malformed bytecode`. Verified bytecode produced by a conforming compiler never reaches it.

The verifier does not re-check Athena's static rules (readonly views, exclusivity, async coloring): those are compile-time guarantees. The VM's own safety does not depend on them.

---

## 14. Hot Reload

- **Module Versions:** a function reference in a frame, closure, generator, or task is `(module, version_id, function index)`. A reload adds a new version; old versions stay loaded while anything refers to them and are collected afterwards like heap objects.
- **Migration Plan:** before applying a reload, the VM computes, for every changed type, a plan mapping old fields to new ones **by name** and old variants to new ones **by discriminant** (SPEC Section 15). The plan is checked in full before any change; any rejection leaves the VM untouched.
- **Globals:** module state migrates by name; added globals take their `init`; a type change rejects the reload.
- **Re-hashing:** every `Dict` and `Set` whose key type changed is rebuilt in the same pass, preserving insertion order.
- **Missing Symbols:** `Call` / `CallForeign` from old code to a function that no longer exists in the new version raise `MissingSymbol`; resolution is by qualified name, cached per call site.
- **`@on_reload`:** after the pass, the VM calls the `on_reload` functions of the reloaded modules in import-dependency order, each in its own fresh task, charged to the host-provided fuel.

---

## 15. Versioning and Compatibility

### 15.1 Format Versions

A format version is `major.minor`.

| Change | Version effect |
| :--- | :--- |
| New opcode, new builtin, new `IntOp` / `FloatOp` code, new optional `CompiledModule` field (encoded as an `Option` at the end of the structure) | minor + 1 |
| Any change of an existing opcode's semantics, operands, or traps | major + 1 |
| Any change of a fuel cost, a cost formula, a declared `std` extern cost, an estimated size, the growth rule, or a normative algorithm (sort, hashing, random generation) | major + 1 |
| A new `VmTrap` kind | minor + 1 (older VMs never produce it) |

### 15.2 Acceptance Rules

- A VM implementing format `M.n` loads bundles of format `M.k` with `k <= n`. It rejects bundles of another major version and bundles of a higher minor version, with an explicit error naming both versions.
- Within one major version, behavior and fuel are identical for every bundle the VM accepts.
- `athena build --format M.k` may target an older minor version of the same major version; using a construct that needs a newer minor version is then a compile-time error.

### 15.3 Relation to Language Versions

The language version (`SPEC.md` v1.10) and the bytecode format (1.0) evolve separately. Each compiler release documents the language versions it accepts and the format versions it can emit. A language change that needs a new instruction raises the format's minor version; a change of runtime semantics raises its major version.

### 15.4 Determinism Across Hosts

Format 1.x fixes everything that determines observable behavior: instruction semantics, fuel, memory estimates, growth, the sort algorithm, the random generator (`STDLIB.md`), hashing given the seed (SPEC Section 8, Hash Algorithm), the text form of floats (SPEC Section 15), identity numbers, float canonicalization, scheduling order, and the defer and cancellation order. A host that registers externs with the same behavior, the same declared costs, and the same `VmConfig` therefore reproduces a session exactly, on native and `wasm32` targets alike.

---

## 16. Textual Assembly Format (`.athasm`)

`.athasm` is a textual form of a bundle. It has two uses:

- **Tests:** the conformance suite builds bundles by hand, including malformed ones, to test the loader and the verifier, and runs hand-written bytecode to test the VM before the compiler exists (`CONFORMANCE.md` Section 10).
- **Inspection:** `athena disasm` prints the bytecode the compiler produced, to debug the compiler and to read the cost of a function.

The format is part of format 1.0: an assembler and a disassembler for format `M.n` accept and produce exactly the opcodes, builtins, and operation codes of `M.n`.

### 16.1 Commands

| Command | Effect |
| :--- | :--- |
| `athena asm <file.athasm> -o <file.athc>` | Assembles a bundle. The assembler checks only the syntax and the names it must resolve; it **never** runs the verifier of Section 13, so malformed bundles can be built on purpose |
| `athena disasm <file.athc>` | Prints the bundle as `.athasm` on stdout, with the position of each instruction as a comment |

**Round trip:** for every bundle produced by a conforming compiler, `athena asm` applied to the output of `athena disasm` gives back the same bytes. The conformance suite checks this property on every bundle it builds.

### 16.2 Lexical Rules

- UTF-8 text, one item per line; indentation is free and has no meaning.
- `//` starts a comment that runs to the end of the line, so the directives of `CONFORMANCE.md` (`//@ …`) are comments here too.
- Integers are decimal (`-12`) or hexadecimal (`0x7F`); floats use the syntax of `EBNF.md` Section 2, plus `nan`, `inf`, and `-inf`; strings use Athena's string literals with their escapes.
- Names are Athena identifiers; qualified names use `.` (`quests.herbs`, `Grid.tile_at`).
- An index operand is written either by **name** (resolved by the assembler: `Call tile_at 2`) or by **number** with `#` (`Call #7 2`). Numbers are taken as they are, even out of range.

### 16.3 Bundle Header

Every header line is optional; the defaults give a valid bundle.

| Line | Default | Effect |
| :--- | :--- | :--- |
| `bundle "<package>" "<version>"` | `"test" "0.0.0"` | `package` and `version` |
| `format <major>.<minor>` | the assembler's format | Header version fields, written as given |
| `magic "<4 chars>"` | `"ATHC"` | Writes another magic, for container tests |
| `flags <release> <debug>` | none | Sets flag bits 0 and 1 |
| `flags-raw <u32>` | — | Writes the flags field as given |
| `hash bad` | correct hash | Writes a content hash that does not match |
| `entry <module>` | the module that defines `main`, if any | `entry` |
| `requires <module>, …` | computed from the imports | `required_modules` |
| `capabilities <name>, …` | computed from the imports | `required_capabilities` |
| `encoding overlong` | canonical encoding | Writes the first integer of the payload with one redundant continuation byte (a non-canonical LEB128 encoding of the same value), for `E7104` tests |
| `truncate <n>` | — | Removes the last `n` bytes of the payload, for decoding tests (`E7104`) |

The content hash is computed over the payload **as written**, so `encoding overlong` and `truncate` fail decoding (`E7104`), not the hash check (`E7103`).

### 16.4 Modules

A bundle contains one or more `module <path>` blocks. Inside a module, items may appear in any order, but each table (constants, types, functions, globals, externs) is numbered in order of appearance. Every item may start with a name and `=` so that operands can refer to it by name.

```text
module quests.herbs
version-id 0x00112233445566778899AABBCCDDEEFF   // default: hash of the module text

import chost: make_counter, Counter

const greeting = str "hello"
const big = int 1234567890123
const half = float 0.5
const v2 = type V2                       // TypeRef; also: type int, type List[int], type const Grid
const origin = record V2 { x: float 0.0, y: float 0.0 }
const pine = variant Tree 20 { }

global count: int = 0                    // init: a constant, or EmptyList, EmptyDict, EmptySet, None
global @public_get spawned: int = 0

extern chost.log(str) -> void
extern chost.ask(str) -> int async

export function main
on-reload refresh
```

### 16.5 Types

```text
type V2 struct
    field x: float public
    field y: float public default x_default
    trait Add[V2, V2]: add = V2.add      // witness table, in trait method order
    flags no_memberwise

type Tree enum
    variant Pine = 20 ()
    variant Oak = 30 (int, str)

type Goblin class
    parent Monster
    field hp: int private
    vtable: describe = Goblin.describe, attack = Monster.attack
    flags final
```

Every field of a `TypeDecl` (Section 3.2) has a keyword; a field that is not written takes its empty value. Decorator uses and docstrings are written `decorator <target> <constant>` and `doc <target> "<text>"`.

### 16.6 Functions

```text
function Grid.tile_at kind=method params=3 locals=4 stack=3 returns=value
    param 0 value                        // receiver
    param 1 value
    param 2 value
    handler cleanup defer L4 L6          // defer block: start label, end label
L0: LoadLocal 1
    LoadLocal 2
    ILt
    JumpIfFalse L3
    ...
```

- The header line gives the fields of Section 3.3: `kind`, `params`, `type-params`, `locals`, `stack` (`max_stack`), `returns`, `captures`. Omitted fields take `kind=plain`, `0`, `returns=void`. A `param <k> value|ref [let]` line describes parameter `k`.
- An instruction is its mnemonic from Section 7 followed by its operands, separated by spaces, in the order of the **Operands** column.
- **Labels** (`L0:`, or any name followed by `:`) mark instruction boundaries. A jump operand written as a label is converted to the `i32` offset relative to the next instruction; a jump operand written `+n` or `-n` is a raw offset, which can point inside an instruction.
- **Operation codes** of `IntOp`, `FloatOp`, `CharCmp`, and builtins of `CallBuiltin` are written by name (`IntOp wrapping_add`, `CallBuiltin list.push 2`) or by number with `#`.
- **`JumpTable`** is written `JumpTable <base> [L1, L2, L3] default L4`.
- **Readonly masks** of `CallExtern` are written as a list of argument positions: `CallExtern chost.log 1 mask [0]`.
- **Raw bytes:** `.bytes 0xFE 0x00` inserts bytes as they are, for invalid opcodes or truncated instructions.

### 16.7 Positions

Unless the module says otherwise, the assembler writes a position table in which every instruction has the line of the `.athasm` file where it is written, and column 1. A `.pos <line> <column>` line sets the position of the instructions that follow, until the next `.pos`. `athena disasm` prints the positions of the compiled source as `.pos` lines, so a round trip preserves them.

### 16.8 Example

```text
// Counts down from 3, printing each value.
module test.countdown

const tint = type int

function main locals=1 stack=2
    PushSmallInt 3
    StoreLocal 0
top:
    LoadLocal 0
    PushSmallInt 0
    IGt
    JumpIfFalse done
    LoadLocal 0
    ToStr tint
    CallBuiltin print 1
    Pop                                  // discards the void result
    LoadLocal 0
    PushSmallInt 1
    ISub
    StoreLocal 0
    LoopBack top
done:
    ReturnVoid
```