# Athena Standard Library (`STDLIB.md`) — v1.4

This document specifies the `std` modules of Athena v1.4. It complements `SPEC.md`, which defines the language, the prelude (`Option`, `Result`, `List`, `Dict`, `Set`, `Range`, `Cell`, `Weak`, `Task`, `print`, `assert`, `unreachable`, ...), the methods of primitives and built-in collections (Sections 0 and 7), and `std.reflect` (Section 14).

> **Changes since v1.3:** `Deque` implements `IterableMut[T]` (C2); `Heap` iterates readonly elements only; `@JsonSkip` requires a default value (C10); `std.testing` may be imported by modules that hold their own tests (C8), and mock conformity is checked (C9).

> **Changes since v1.2:** accessors of `Deque` and `Heap` return `self T` (B20); `Json` variants have discriminants (B18) and its accessors return `self Json`; `std.json` provides `@JsonName` and `@JsonSkip` (B3, B29), encodes enums by discriminant, and rejects cycles (B28); new modules `std.hash` (B1) and `std.testing` (B26).

## Conventions

- **Declaration Files:** Every module is a `.ath` file of the `stdlib/` directory, shipped with the toolchain: `stdlib/math.ath` declares `std.math` (SPEC Section 10). The listings below **are** those files: native functions are `@extern` declarations, and functions written in Athena show their body. Editors and the type checker read the same files.
- **Documentation:** Every public declaration carries a `///` comment, available at runtime through `std.reflect`.
- **Import Required:** Every module must be imported explicitly (`from std.math import sqrt`, `import std.random as random`).
- **Failure Model:**
  - A failure caused by the **environment** (missing file, invalid JSON, malformed input) returns `Err(...)`. Each module uses `Error` or its own error type implementing `Error`.
  - A violated **precondition** that the caller controls (`range(5, 2)`, a byte value of `300`) raises `VmTrap::InvalidArgument`.
- **Determinism:** Unless a function is marked as an input from the host or the environment, it produces bit-identical results on every platform (SPEC Section 15).

## Module Availability

| Module | Content | Standalone CLI | Embedded | Deterministic |
| :--- | :--- | :--- | :--- | :--- |
| `std.math` | Math functions and constants | Registered | Host decides (recommended) | Yes |
| `std.random` | Seeded random generator `Rng` | Registered | Host decides (recommended) | Yes |
| `std.collections` | `Deque[T]`, `Heap[T]` | Registered | Host decides (recommended) | Yes |
| `std.text` | Formatting, padding, `StringBuilder` | Registered | Host decides (recommended) | Yes |
| `std.bytes` | `Bytes` buffer | Registered | Host decides (recommended) | Yes |
| `std.json` | JSON values, parsing, serialization | Registered | Host decides | Yes (`encode` / `decode` require `std.reflect`) |
| `std.hash` | Seed-independent hash functions | Registered | Host decides (recommended) | Yes |
| `std.testing` | Test clock and task control | Under `athena test` only | Never | Yes |
| `std.time` | Clock, `sleep`, timeouts, `Stopwatch` | Registered (real clock) | Host decides (host time source) | Given the time source |
| `std.env` | Arguments, environment variables | Registered | Not registered by default | Input |
| `std.io` | Console input and output | Registered | Not registered by default | Input / output |
| `std.fs` | File system | Registered | Not registered by default | Input / output |
| `std.reflect`, `std.reflect.private` | Reflection (SPEC Section 14) | Registered | Host decides (capabilities) | Yes |

---

## `std.math`

Constants, transcendental functions, and game-oriented helpers. Every native function is implemented with a pure-Rust `libm`, so results are bit-identical on native and `wasm32` targets.

```
// File: stdlib/math.ath (module: std.math)

/// Ratio of a circle's circumference to its diameter.
@public
comptime PI: float = 3.141592653589793

/// Full turn in radians (2 × PI).
@public
comptime TAU: float = 6.283185307179586

/// Euler's number.
@public
comptime E: float = 2.718281828459045

/// Square root. Returns NaN for negative inputs.
@public
@extern
def sqrt(x: float) -> float

/// Cube root.
@public
@extern
def cbrt(x: float) -> float

/// `base` raised to the power `exponent`.
@public
@extern
def pow(base: float, exponent: float) -> float

/// `base` raised to an integer power (exact repeated multiplication).
@public
@extern
def powi(base: float, exponent: int) -> float

/// e raised to the power `x`.
@public
@extern
def exp(x: float) -> float

/// Natural logarithm. NaN for negative inputs, -INFINITY for 0.0.
@public
@extern
def ln(x: float) -> float

/// Base-2 logarithm.
@public
@extern
def log2(x: float) -> float

/// Base-10 logarithm.
@public
@extern
def log10(x: float) -> float

/// Sine of an angle in radians.
@public
@extern
def sin(x: float) -> float

/// Cosine of an angle in radians.
@public
@extern
def cos(x: float) -> float

/// Tangent of an angle in radians.
@public
@extern
def tan(x: float) -> float

/// Arcsine, in radians, in [-PI/2, PI/2]. NaN outside [-1, 1].
@public
@extern
def asin(x: float) -> float

/// Arccosine, in radians, in [0, PI]. NaN outside [-1, 1].
@public
@extern
def acos(x: float) -> float

/// Arctangent, in radians, in [-PI/2, PI/2].
@public
@extern
def atan(x: float) -> float

/// Angle of the vector (x, y), in radians, in [-PI, PI].
@public
@extern
def atan2(y: float, x: float) -> float

/// Hyperbolic sine.
@public
@extern
def sinh(x: float) -> float

/// Hyperbolic cosine.
@public
@extern
def cosh(x: float) -> float

/// Hyperbolic tangent.
@public
@extern
def tanh(x: float) -> float

/// Length of the vector (x, y), without intermediate overflow.
@public
@extern
def hypot(x: float, y: float) -> float

/// Degrees to radians.
@public
def to_radians(degrees: float) -> float:
    return degrees * (PI / 180.0)

/// Radians to degrees.
@public
def to_degrees(radians: float) -> float:
    return radians * (180.0 / PI)

/// Linear interpolation: `a + (b - a) * t`. `t` is not clamped.
@public
def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t

/// Position of `x` between `a` and `b` (inverse of `lerp`). NaN if `a == b`.
@public
def inverse_lerp(a: float, b: float, x: float) -> float:
    return (x - a) / (b - a)

/// Maps `x` from the range [in_min, in_max] to [out_min, out_max], without clamping.
@public
def remap(x: float, in_min: float, in_max: float, out_min: float, out_max: float) -> float:
    return lerp(out_min, out_max, inverse_lerp(in_min, in_max, x))

/// Hermite interpolation between 0.0 and 1.0 as `x` goes from `edge0` to `edge1`.
@public
def smoothstep(edge0: float, edge1: float, x: float) -> float:
    const t = inverse_lerp(edge0, edge1, x).clamp(0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)

/// True if `a` and `b` differ by at most `epsilon`.
@public
def approx_eq(a: float, b: float, epsilon: float = 1.0e-9) -> bool:
    return (a - b).abs() <= epsilon

/// Greatest common divisor (always >= 0). Traps with IntegerOverflow if an argument is int.MIN.
@public
def gcd(a: int, b: int) -> int:
    let x = a.abs()
    let y = b.abs()
    while y != 0:
        const r = x % y
        x = y
        y = r
    return x

/// Least common multiple (always >= 0). Traps with IntegerOverflow if the result does not fit.
@public
def lcm(a: int, b: int) -> int:
    if a == 0 or b == 0:
        return 0
    return (a / gcd(a, b) * b).abs()
```

---

## `std.random`

A single deterministic generator type. There is no global random source: every generator is created from an explicit seed, so a game session can be replayed from its seeds.

### Algorithms (Normative)

The algorithms are part of the specification, so every implementation produces the same sequences.

| Operation | Algorithm |
| :--- | :--- |
| Generator | xoshiro256** (state of four 64-bit words) |
| `Rng.seeded(seed)` | The four state words are the first four outputs of SplitMix64 seeded with `seed` |
| `next_int()` | One xoshiro256** output, reinterpreted as a signed `int` |
| `next_float()` | `(next_int() logically shifted right by 11) × 2⁻⁵³`, in [0.0, 1.0) |
| `range(lo, hi)` | Lemire's multiply-and-reject method over the span `hi - lo` (unbiased) |
| `float_range(lo, hi)` | `lo + next_float() × (hi - lo)` |
| `chance(p)` | `next_float() < p` |
| `shuffle(items)` | Fisher–Yates from the last index down, with `j = range(0, i + 1)` |
| `weighted_index(weights)` | `r = next_float() × total`, then the first index whose cumulative weight exceeds `r` |
| `fork()` | `Rng.seeded(next_int())` |

```
// File: stdlib/random.ath (module: std.random)

/// Deterministic pseudo-random generator (xoshiro256**).
/// Methods that draw numbers advance the state and require a mutable path.
@public
@extern
class Rng:
    /// Creates a generator from a seed. Equal seeds give equal sequences.
    @public
    @static
    def seeded(seed: int) -> Rng

    /// Restores a generator saved with `save_state`. Err if the state is all zeros.
    @public
    @static
    def from_state(state: Array[int, 4]) -> Result[Rng, Error]

    /// Returns the four state words, to persist the generator in a save file.
    @public
    def save_state(self) -> Array[int, 4]

    /// Uniform integer over the whole int range.
    @public
    def next_int(let self) -> int

    /// Uniform integer in [lo, hi). Traps with InvalidArgument if lo >= hi.
    @public
    def range(let self, lo: int, hi: int) -> int

    /// Uniform integer in [lo, hi]. Traps with InvalidArgument if lo > hi.
    @public
    def range_inclusive(let self, lo: int, hi: int) -> int

    /// Uniform float in [0.0, 1.0).
    @public
    def next_float(let self) -> float

    /// Uniform float in [lo, hi). Traps with InvalidArgument if lo >= hi or a bound is not finite.
    @public
    def float_range(let self, lo: float, hi: float) -> float

    /// True with probability `p` (p <= 0.0 is never, p >= 1.0 is always).
    @public
    def chance(let self, p: float) -> bool

    /// A uniformly chosen element, or None if `items` is empty.
    @public
    def pick[T](let self, items: List[T]) -> Option[const T]

    /// Shuffles `items` in place.
    @public
    def shuffle[T](let self, let items: List[T])

    /// Index chosen with probability proportional to its weight.
    /// None if `weights` is empty, contains a negative or non-finite weight, or sums to 0.0.
    @public
    def weighted_index(let self, weights: List[float]) -> Option[int]

    /// An independent generator derived from this one (advances this generator once).
    @public
    def fork(let self) -> Rng
```

```
from std.random import Rng

def roll_loot(let rng: Rng) -> str:
    const table: List[str] = ["copper", "silver", "gold"]
    const weights: List[float] = [70.0, 25.0, 5.0]
    const i = rng.weighted_index(weights) else 0
    return table[i]
```

---

## `std.collections`

Collections not included in the prelude. Both are reference types with the same mutability, iteration, and concurrent-modification rules as `List` (SPEC Section 7). User types cannot overload indexing, so elements are read with `get(i)`.

### Determinism of `Heap`

`Heap[T]` is a binary min-heap ordered by `compare` (the total order for `float`). Its operations are normative: `push` appends then sifts up; `pop` swaps the root with the last element, removes it, then sifts down, choosing the **left** child when both children compare `Equal`. Iteration follows the internal array order. Every implementation therefore yields identical results, ties included.

For a max-heap, push negated priorities. For a priority queue, push tuples `(priority, item)`: tuples of `Comparable` values are compared lexicographically.

```
// File: stdlib/collections.ath (module: std.collections)

/// Double-ended queue backed by a ring buffer.
/// Implements `IterableMut[T]`: `for let x in deque` modifies the elements in place.
@public
@extern
class Deque[T]:
    /// Empty deque.
    @public
    @static
    def new() -> Deque[T]

    /// Empty deque with room for `n` elements. Traps with InvalidArgument if n < 0.
    @public
    @static
    def with_capacity(n: int) -> Deque[T]

    /// Number of elements. O(1).
    @public
    def len(self) -> int

    /// True if the deque has no element. O(1).
    @public
    def is_empty(self) -> bool

    /// Adds an element at the back. O(1) amortized.
    @public
    def push_back(let self, value: T)

    /// Adds an element at the front. O(1) amortized.
    @public
    def push_front(let self, value: T)

    /// Removes the back element. O(1).
    @public
    def pop_back(let self) -> Option[T]

    /// Removes the front element. O(1).
    @public
    def pop_front(let self) -> Option[T]

    /// Front element without removing it, with the receiver's access mode. O(1).
    @public
    def front(self) -> Option[self T]

    /// Back element without removing it, with the receiver's access mode. O(1).
    @public
    def back(self) -> Option[self T]

    /// Element at index `i` (0 = front), with the receiver's access mode. O(1).
    @public
    def get(self, i: int) -> Option[self T]

    /// Replaces the element at index `i`. Traps with IndexOutOfBounds. O(1).
    @public
    def set(let self, i: int, value: T)

    /// True if an element equals `value`. O(n).
    @public
    def contains(self, value: T) -> bool

    /// Removes every element. O(n).
    @public
    def clear(let self)

    /// Elements from front to back, with the receiver's access mode.
    @public
    def iter(self) -> Generator[self T]

    /// Number of slots visited by `for let` (same as `len`).
    @public
    def slot_count(self) -> int

    /// Element at slot `i`, with the receiver's access mode. Traps with IndexOutOfBounds.
    @public
    def slot_get(self, i: int) -> self T

    /// Replaces the element at slot `i`. Traps with IndexOutOfBounds.
    @public
    def slot_set(let self, i: int, value: T)

    /// Copies the elements, front to back, into a new List. O(n).
    @public
    def to_list(self) -> List[T]


/// Binary min-heap: `pop` returns the smallest element according to `compare`.
@public
@extern
class Heap[T: Comparable]:
    /// Empty heap.
    @public
    @static
    def new() -> Heap[T]

    /// Builds a heap from a list in O(n).
    @public
    @static
    def from_list(items: List[T]) -> Heap[T]

    /// Number of elements. O(1).
    @public
    def len(self) -> int

    /// True if the heap has no element. O(1).
    @public
    def is_empty(self) -> bool

    /// Inserts an element. O(log n).
    @public
    def push(let self, value: T)

    /// Removes and returns the smallest element. O(log n).
    @public
    def pop(let self) -> Option[T]

    /// Smallest element without removing it, always readonly (modifying it could break the heap order). O(1).
    @public
    def peek(self) -> Option[const T]

    /// Removes every element. O(n).
    @public
    def clear(let self)

    /// Removes every element and returns them in ascending order. O(n log n).
    @public
    def drain_sorted(let self) -> List[T]

    /// Elements in internal order (not sorted), always readonly: `Heap` does not implement
    /// `Iterable[T]`, so it is traversed with `for x in heap.iter()`.
    @public
    def iter(self) -> Generator[const T]
```

```
from std.collections import Heap

def cheapest_first(costs: Dict[str, int]) -> List[str]:
    let queue: Heap[(int, str)] = Heap.new()
    for name, cost in costs:
        queue.push((cost, name))
    let order: List[str] = []
    while let entry = queue.pop():
        order.push(entry.1)
    return order
```

---

## `std.text`

Text formatting and efficient string building. Widths and lengths in this module count Unicode scalars (`char_count`), not bytes.

### Formatting Rules (Normative)

- `format_float(x, decimals)` rounds the **exact decimal value** of the `f64` half away from zero, then prints exactly `decimals` digits after the point. `NaN` prints `NaN`, infinities print `inf` and `-inf`.
- Negative numbers in `to_hex`, `to_binary`, and `thousands` are printed as a sign followed by the magnitude (`to_hex(-255) == "-ff"`), including `int.MIN`.

```
// File: stdlib/text.ath (module: std.text)

/// Mutable buffer for building a string in linear time.
@public
@extern
class StringBuilder:
    /// Empty builder.
    @public
    @static
    def new() -> StringBuilder

    /// Empty builder with room for `bytes` bytes. Traps with InvalidArgument if bytes < 0.
    @public
    @static
    def with_capacity(bytes: int) -> StringBuilder

    /// Appends text.
    @public
    def push(let self, text: str)

    /// Appends one character.
    @public
    def push_char(let self, c: char)

    /// Appends text followed by "\n".
    @public
    def push_line(let self, text: str)

    /// Current length in bytes.
    @public
    def len(self) -> int

    /// Empties the builder.
    @public
    def clear(let self)

    /// The accumulated string (the builder stays usable).
    @public
    def build(self) -> str

/// `x` with exactly `decimals` digits after the point (0 to 17).
/// Traps with InvalidArgument if decimals is outside that range.
@public
@extern
def format_float(x: float, decimals: int) -> str

/// `x` with a separator every three digits: thousands(1234567) == "1,234,567".
@public
@extern
def thousands(x: int, sep: char = ',') -> str

/// Hexadecimal digits of `x`, without prefix.
@public
@extern
def to_hex(x: int, uppercase: bool = false) -> str

/// Binary digits of `x`, without prefix.
@public
@extern
def to_binary(x: int) -> str

/// Parses an integer in base `radix` (2 to 36). An optional leading '-' is accepted.
/// Traps with InvalidArgument if radix is outside 2..=36.
@public
@extern
def parse_int_radix(text: str, radix: int) -> Result[int, Error]

/// Pads `text` on the left with `fill` up to `width` characters.
@public
@extern
def pad_left(text: str, width: int, fill: char = ' ') -> str

/// Pads `text` on the right with `fill` up to `width` characters.
@public
@extern
def pad_right(text: str, width: int, fill: char = ' ') -> str

/// Centers `text` in `width` characters (extra padding goes to the right).
@public
@extern
def center(text: str, width: int, fill: char = ' ') -> str

/// Shortens `text` to at most `max_chars` characters, ending with `ellipsis` when cut.
@public
@extern
def truncate(text: str, max_chars: int, ellipsis: str = "…") -> str

/// Splits `text` into lines of at most `width` characters, breaking at spaces.
/// A word longer than `width` is split. Existing line breaks are kept.
@public
@extern
def wrap(text: str, width: int) -> List[str]

/// True if `text` is empty or contains only whitespace.
@public
def is_blank(text: str) -> bool:
    return text.trim().is_empty()
```

```
from std.text import format_float, pad_left, wrap

def hud_line(label: str, value: float) -> str:
    return pad_left(label, 12) + ": " + format_float(value, 2)

def dialogue_lines(text: str) -> List[str]:
    return wrap(text, 40)
```

---

## `std.bytes`

Raw byte buffers, used for binary file formats, network payloads passed to the host, and checksums. A byte is an `int` in `0..=255`. Multi-byte reads and writes are explicit about endianness (`_le` / `_be`). `Bytes` compares and hashes by content.

```
// File: stdlib/bytes.ath (module: std.bytes)

/// Growable buffer of bytes. Compared and hashed by content.
@public
@extern
class Bytes:
    /// Empty buffer.
    @public
    @static
    def new() -> Bytes

    /// Empty buffer with room for `n` bytes. Traps with InvalidArgument if n < 0.
    @public
    @static
    def with_capacity(n: int) -> Bytes

    /// UTF-8 encoding of `text`.
    @public
    @static
    def from_str(text: str) -> Bytes

    /// Buffer from a list of byte values. Traps with InvalidArgument if a value is outside 0..=255.
    @public
    @static
    def from_list(values: List[int]) -> Bytes

    /// Decodes a hexadecimal string ("0aff"). Err on odd length or invalid digit.
    @public
    @static
    def from_hex(text: str) -> Result[Bytes, Error]

    /// Number of bytes.
    @public
    def len(self) -> int

    /// True if the buffer is empty.
    @public
    def is_empty(self) -> bool

    /// Byte at `i`, or None if out of bounds.
    @public
    def get(self, i: int) -> Option[int]

    /// Replaces the byte at `i`. Traps with IndexOutOfBounds, or InvalidArgument if value is outside 0..=255.
    @public
    def set(let self, i: int, value: int)

    /// Appends one byte. Traps with InvalidArgument if value is outside 0..=255.
    @public
    def push(let self, value: int)

    /// Appends the content of another buffer.
    @public
    def extend(let self, other: Bytes)

    /// Copy of the bytes in [start, end). Traps with IndexOutOfBounds.
    @public
    def copy_range(self, start: int, end: int) -> Bytes

    /// Removes every byte.
    @public
    def clear(let self)

    /// Reads an unsigned 8-bit value at `offset`.
    @public
    def read_u8(self, offset: int) -> Option[int]

    /// Reads an unsigned 16-bit little-endian value.
    @public
    def read_u16_le(self, offset: int) -> Option[int]

    /// Reads an unsigned 16-bit big-endian value.
    @public
    def read_u16_be(self, offset: int) -> Option[int]

    /// Reads a signed 32-bit little-endian value.
    @public
    def read_i32_le(self, offset: int) -> Option[int]

    /// Reads a signed 32-bit big-endian value.
    @public
    def read_i32_be(self, offset: int) -> Option[int]

    /// Reads an unsigned 32-bit little-endian value.
    @public
    def read_u32_le(self, offset: int) -> Option[int]

    /// Reads a signed 64-bit little-endian value.
    @public
    def read_i64_le(self, offset: int) -> Option[int]

    /// Reads a 32-bit little-endian float, widened to float.
    @public
    def read_f32_le(self, offset: int) -> Option[float]

    /// Reads a 64-bit little-endian float.
    @public
    def read_f64_le(self, offset: int) -> Option[float]

    /// Appends a 16-bit little-endian value. Traps with InvalidArgument if it does not fit in 16 bits.
    @public
    def write_u16_le(let self, value: int)

    /// Appends a signed 32-bit little-endian value. Traps with InvalidArgument if it does not fit.
    @public
    def write_i32_le(let self, value: int)

    /// Appends an unsigned 32-bit little-endian value. Traps with InvalidArgument if it does not fit.
    @public
    def write_u32_le(let self, value: int)

    /// Appends a 64-bit little-endian value.
    @public
    def write_i64_le(let self, value: int)

    /// Appends a float narrowed to 32 bits, little-endian (round to nearest even).
    @public
    def write_f32_le(let self, value: float)

    /// Appends a 64-bit little-endian float.
    @public
    def write_f64_le(let self, value: float)

    /// Decodes the buffer as UTF-8.
    @public
    def to_str(self) -> Result[str, Error]

    /// Lowercase hexadecimal representation ("0aff").
    @public
    def to_hex(self) -> str

    /// Copies the bytes into a List[int].
    @public
    def to_list(self) -> List[int]

    /// CRC-32 (IEEE 802.3) checksum of the buffer.
    @public
    def crc32(self) -> int
```

---

## `std.json`

JSON values, parsing, and deterministic serialization. Save files and configuration are the main use. The reflective helpers `encode` and `decode` convert script types automatically.

### Rules (Normative)

- **Numbers:** A JSON number written without `.` or exponent that fits in `int` parses as `Json.Int`; every other number parses as `Json.Float`.
- **Objects:** Keys keep their order of appearance. A duplicated key is a parse error.
- **Output:** `stringify` writes keys in insertion order, floats in the normative form of SPEC Section 15 (`2.0`, `1.0e21`), and no whitespace. `NaN` and infinities cannot be written and make `stringify` return `Err`.
- **Variant Names:** `Seq` and `Object` are used instead of `Array` and `List`, because prelude names cannot be variant names (SPEC Section 9).
- **Cycles:** `encode` keeps the identities of the objects being encoded; meeting one of them again returns `Err` instead of looping. An object referenced twice (without a cycle) is written twice, and `decode` creates two distinct objects: shared references are not preserved.

### `encode` and `decode`

They require the `std.reflect` capability and return `Err` without it. Private fields are included only with `std.reflect.private`. Two decorators of `std.json` control the mapping, on any field: `@JsonName("key")` uses another key (for example a key that is an Athena keyword, such as `type`), and `@JsonSkip` leaves the field out of `encode` and gives it its default value in `decode`; a `@JsonSkip` field without a default value is a compile-time error.

| Athena value | JSON |
| :--- | :--- |
| `bool`, `int`, `float`, `str` | `Bool`, `Int`, `Float`, `Str` |
| `char` | One-character `Str` |
| `struct`, `class` | `Object` with one key per field, in declaration order |
| Unit-only enum | `Int` holding the discriminant |
| Payload enum | `Object` with a `"variant"` key holding the variant's **discriminant**, plus one key per payload field. Renaming a variant therefore never breaks saved data |
| `Option[T]` | `Null` for `None`, the encoded value for `Some` |
| `List`, `Array`, `Set`, tuple | `Seq` |
| `Dict[str, V]` | `Object` |
| `Dict` with non-`str` keys, function values, handles, `Bytes` | `Err` |

`decode` uses `std.reflect.construct`, so missing fields take their `attr` default and `Validatable.validate()` runs on the result.

```
// File: stdlib/json.ath (module: std.json)

/// A JSON value.
@public
enum Json:
    Null = 10
    Bool(value: bool) = 20
    Int(value: int) = 30
    Float(value: float) = 40
    Str(value: str) = 50
    Seq(items: List[Json]) = 60
    Object(fields: Dict[str, Json]) = 70

    /// Value of `key` if this is an Object containing it, with the receiver's access mode.
    @public
    def get(self, key: str) -> Option[self Json]:
        return match self:
            Json.Object(fields): fields.get(key)
            _: None

    /// Element `i` if this is a Seq long enough, with the receiver's access mode.
    @public
    def at(self, i: int) -> Option[self Json]:
        return match self:
            Json.Seq(items): items.get(i)
            _: None

    /// The integer if this is an Int.
    @public
    def as_int(self) -> Option[int]:
        return match self:
            Json.Int(n): Some(n)
            _: None

    /// The number if this is a Float or an Int (converted).
    @public
    def as_float(self) -> Option[float]:
        return match self:
            Json.Float(x): Some(x)
            Json.Int(n): Some(n as float)
            _: None

    /// The boolean if this is a Bool.
    @public
    def as_bool(self) -> Option[bool]:
        return match self:
            Json.Bool(b): Some(b)
            _: None

    /// The string if this is a Str.
    @public
    def as_str(self) -> Option[str]:
        return match self:
            Json.Str(s): Some(s)
            _: None

    /// True if this is Null.
    @public
    def is_null(self) -> bool:
        return match self:
            Json.Null: true
            _: false

/// Uses `key` instead of the field name in JSON (for keys that are Athena keywords, or renamed fields).
@public
@decorator
struct JsonName:
    @public
    attr key: str

/// Leaves the field out of `encode`; `decode` gives it its default value.
/// The field must have a default value (compile-time error otherwise).
@public
@decorator
struct JsonSkip:
    pass

/// Position and description of a parse error.
@public
struct JsonError:
    @public
    attr line: int
    @public
    attr column: int
    @public
    attr message: str

    impl Printable:
        def to_str(self) -> str:
            return f"JSON error at {self.line}:{self.column}: {self.message}"

    impl Error:
        pass

/// Parses a JSON document.
@public
@extern
def parse(text: str) -> Result[Json, JsonError]

/// Compact JSON text. Err if the value contains NaN or an infinity.
@public
@extern
def stringify(value: Json) -> Result[str, Error]

/// Indented JSON text (`indent` spaces per level).
@public
@extern
def stringify_pretty(value: Json, indent: int = 2) -> Result[str, Error]

/// Converts any script value to Json (requires std.reflect).
@public
@extern
def encode[T](value: T) -> Result[Json, Error]

/// Builds a value of type T from Json (requires std.reflect).
@public
@extern
def decode[T](json: Json) -> Result[T, Error]
```

```
from std.json import encode, decode, stringify, parse

from std.json import JsonName, JsonSkip

struct SaveSlot:
    @public
    attr player: str
    @public
    attr level: int = 1
    @public
    @JsonName("type")
    attr kind: str = "standard"
    @private
    @JsonSkip
    attr cache: str = ""

def save(slot: SaveSlot) -> Result[str, Error]:
    const json = try encode(slot)
    return stringify(json)

def load(text: str) -> Result[SaveSlot, Error]:
    const json = try parse(text)
    return decode[SaveSlot](json)
```

---

## `std.time`

Time measured on the VM's **time source**, suspension, and timeouts.

### Time Source (Normative)

- **Standalone CLI:** a monotonic real clock that starts at `0.0` when the VM starts.
- **Embedded:** the time source is part of `VmConfig`. The default is a manual clock advanced by the host with `vm.advance_time(seconds)`, typically once per game tick. A replay that advances time identically reproduces the same behavior.
- `now()` returns the time source value. `sleep(s)` suspends the task until the time source reaches `now() + s`; deadlines are checked at each `vm.run_tasks`, and tasks whose deadlines have passed resume in deadline order, ties in the order they started sleeping.
- `unix_time()` is a wall clock and therefore an input: it returns `None` when the host does not expose one.
- **Under `athena test`:** the time source is a manual clock starting at `0.0`, advanced by `std.testing.advance_time` (see `std.testing`).

```
// File: stdlib/time.ath (module: std.time)

/// Seconds elapsed on the VM's time source.
@public
@extern
def now() -> float

/// Wall-clock time in whole seconds since the Unix epoch, if the host exposes it.
@public
@extern
def unix_time() -> Option[int]

/// Suspends the task for `seconds` of time-source time. Traps with InvalidArgument if seconds is negative or NaN.
@public
@extern
async def sleep(seconds: float)

/// Suspends the task until the next `vm.run_tasks` pass (one game tick).
@public
@extern
async def yield_now()

/// Runs `f` as a child task. Returns None, after cancelling the child, if it has not finished within `seconds`.
@public
@extern
async def with_timeout[T](seconds: float, f: async fn() -> T) -> Option[T]

/// Measures elapsed time-source time.
@public
class Stopwatch:
    @private
    attr started: float = 0.0

    /// Starts measuring now.
    @public
    @constructor
    def start(self):
        self.started = now()

    /// Seconds since start or the last restart.
    @public
    def elapsed(self) -> float:
        return now() - self.started

    /// Returns the elapsed time and starts measuring again.
    @public
    def restart(let self) -> float:
        const current = now()
        const lap = current - self.started
        self.started = current
        return lap
```

---

## `std.hash`

Hash functions whose results depend only on their input, never on the VM's hash seed. Use them for procedural generation (a tile variation from its coordinates), checksums, and anything persisted. `Hashable.hash()`, which depends on the seed, must not be used for these purposes (SPEC Section 15).

```
// File: stdlib/hash.ath (module: std.hash)
from std.bytes import Bytes

/// 64-bit FNV-1a of a byte buffer, as a signed int.
@public
@extern
def fnv1a(data: Bytes) -> int

/// 64-bit FNV-1a of the UTF-8 bytes of a string, as a signed int.
@public
@extern
def fnv1a_str(text: str) -> int

/// Scrambles an integer into a well-distributed one (SplitMix64 finalizer).
@public
def mix(x: int) -> int:
    let z = x.wrapping_add(-7046029254386353131)
    z = (z ^ z.lshr(30)).wrapping_mul(-4658895280553007687)
    z = (z ^ z.lshr(27)).wrapping_mul(-7723592293110705685)
    return z ^ z.lshr(31)

/// Combines two hashes, order-sensitive: combine(a, b) != combine(b, a) in general.
@public
def combine(a: int, b: int) -> int:
    return mix(a ^ mix(b))
```

```
from std.hash import combine

def tile_variant(x: int, y: int, variants: int) -> int:
    return combine(x, y).rem_euclid(variants)
```

---

## `std.testing`

Available only under `athena test`. A module may import it when only its `@test` functions use it: such an import is removed from builds with the tests (SPEC Section 16). Non-test code that uses it is a compile-time error.

### Test Doubles for Host Modules (Normative)

For a host module declared in `host/world.ath`, a file `host/world.mock.ath` gives script implementations of its declarations: the same names and signatures, with bodies, and ordinary classes in place of `@extern class`. `athena test` loads it in place of the host module. Mocks may keep state in module `let` bindings so that tests can inspect what the code under test did. `athena test` checks that the mock declares every member of the real module with the same signature; members the mock adds are visible only from `@test` functions and `.mock.ath` files. A mock class standing for an `@extern class` automatically gets `is_alive() -> bool`, which returns `true`.

```
// File: stdlib/testing.ath (module: std.testing)

/// Advances the test clock by `seconds`, then runs every task whose deadline has passed, in deadline order.
/// Traps with InvalidArgument if seconds is negative or NaN.
@public
@extern
def advance_time(seconds: float)

/// Runs scheduled tasks until none can make progress, without moving the clock.
@public
@extern
def run_pending()

/// Current value of the test clock.
@public
@extern
def now() -> float
```

```
// File: scripts/host/world.mock.ath
@public
class PlayerHandle:
    @public(get)
    attr gold: int = 0

    @public
    @constructor
    def fake(self):
        pass

    @public
    def give_gold(let self, amount: int) -> Result[void, Error]:
        self.gold += amount
        return Ok()
```

```
// File: scripts/quests/reward_test.ath
from std.testing import advance_time
from host.world import PlayerHandle
from quests.reward import pay_after_delay

@test
async def pays_after_two_seconds():
    let player = PlayerHandle.fake()
    const task = spawn pay_after_delay(let player, 50)
    advance_time(2.0)
    _ = await task.join()
    assert(player.gold == 50, "the reward should be paid")
```

---

## `std.env`

Access to the process environment. These values are **inputs**: two runs with different arguments or variables may behave differently. Not registered by default in embedded mode.

```
// File: stdlib/env.ath (module: std.env)

/// Arguments written after `--` on the athena command line.
@public
@extern
def args() -> List[str]

/// Value of an environment variable, or None if it is not set or not valid UTF-8.
@public
@extern
def var(name: str) -> Option[str]

/// Directory from which the program was started.
@public
@extern
def cwd() -> str
```

---

## `std.io`

Console input and output for standalone programs. `print` (prelude) writes a value and a newline to stdout; this module adds the rest. Not registered by default in embedded mode.

```
// File: stdlib/io.ath (module: std.io)

/// Writes text to stdout without a trailing newline.
@public
@extern
def write(text: str)

/// Writes text and a newline to stderr.
@public
@extern
def eprint(text: str)

/// Flushes stdout.
@public
@extern
def flush()

/// Reads one line from stdin without its line ending. None at end of input.
/// Blocks the VM until a line is available (standalone use only).
@public
@extern
def read_line() -> Option[str]
```

```
from std.io import write, flush, read_line

def ask_name() -> str:
    write("Name: ")
    flush()
    return read_line() else "stranger"
```

---

## `std.fs`

File system access for standalone programs. Not registered by default in embedded mode: an embedded host exposes its own storage API instead.

### Paths (Normative)

- Paths use `/` as separator on every platform.
- Relative paths are resolved against the **file-system root**: the project directory by default, or the directory given with `athena run --fs-root <dir>`.
- A path that resolves outside the root (through `..` or a symbolic link) fails with `IoErrorKind.OutsideRoot`.
- `list_dir` returns names sorted by their UTF-8 bytes, so the order is the same on every platform.

```
// File: stdlib/fs.ath (module: std.fs)
from std.bytes import Bytes

/// Category of a file-system failure.
@public
enum IoErrorKind:
    NotFound = 10
    PermissionDenied = 20
    AlreadyExists = 30
    InvalidData = 40
    IsDirectory = 50
    NotDirectory = 60
    OutsideRoot = 70
    Other = 100

/// A failed file-system operation.
@public
struct IoError:
    @public
    attr kind: IoErrorKind
    @public
    attr path: str
    @public
    attr message: str

    impl Printable:
        def to_str(self) -> str:
            return f"{self.path}: {self.message}"

    impl Error:
        pass

/// Reads a whole file as UTF-8 text (InvalidData if it is not valid UTF-8).
@public
@extern
def read_text(path: str) -> Result[str, IoError]

/// Reads a whole file as bytes.
@public
@extern
def read_bytes(path: str) -> Result[Bytes, IoError]

/// Creates or truncates a file and writes text to it.
@public
@extern
def write_text(path: str, text: str) -> Result[void, IoError]

/// Creates or truncates a file and writes bytes to it.
@public
@extern
def write_bytes(path: str, data: Bytes) -> Result[void, IoError]

/// Appends text to a file, creating it if needed.
@public
@extern
def append_text(path: str, text: str) -> Result[void, IoError]

/// True if something exists at `path`.
@public
@extern
def exists(path: str) -> bool

/// True if `path` is a regular file.
@public
@extern
def is_file(path: str) -> bool

/// True if `path` is a directory.
@public
@extern
def is_dir(path: str) -> bool

/// Names of the entries of a directory, sorted by UTF-8 bytes.
@public
@extern
def list_dir(path: str) -> Result[List[str], IoError]

/// Creates a directory and its missing parents.
@public
@extern
def create_dir_all(path: str) -> Result[void, IoError]

/// Deletes a file.
@public
@extern
def remove_file(path: str) -> Result[void, IoError]

/// Deletes an empty directory.
@public
@extern
def remove_dir(path: str) -> Result[void, IoError]

/// Moves or renames a file or directory (replaces an existing file at `target`).
@public
@extern
def rename(source: str, target: str) -> Result[void, IoError]

/// Copies a file (replaces an existing file at `target`).
@public
@extern
def copy_file(source: str, target: str) -> Result[void, IoError]
```

```
from std.fs import read_text, write_text, IoErrorKind

def load_settings() -> Result[str, Error]:
    const text = read_text("config/settings.json") catch err:
        if err.kind == IoErrorKind.NotFound:
            return Ok("{}")
        return Err(err)
    return Ok(text)
```

---

## `std.reflect` and `std.reflect.private`

Specified in SPEC Section 14 (capabilities, `ReflectValue`, complete signatures). `std.reflect.private` is a capability, not an importable module: it widens what `std.reflect` functions may access.

---

## Out of Scope (v1)

- **Regular expressions:** no `std.regex` in v1.
- **Networking, threads, processes:** provided by the host through `@extern` modules, never by `std`.
- **Date and time-zone handling:** `std.time` only measures elapsed time; calendar handling is left to the host.
- **Compression and cryptographic hashing:** only `Bytes.crc32` is provided.