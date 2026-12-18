# Athena Embedding API (`EMBEDDING.md`) — version 1.0

This document specifies the Rust API through which a host embeds Athena: compiling sources, configuring and creating a VM, registering host modules, loading bundles, calling scripts, driving the scheduler, completing asynchronous operations, holding script values, collecting garbage, advancing time, and hot reloading. It details SPEC Section 15 (`SPEC.md` v1.10) and relies on `BYTECODE.md` 1.0 and `DIAGNOSTICS.md` 1.0.

**Normative:** observable behavior (what each call does to the VM, in which order, with which fuel and events), the guarantees listed in Section 14, and the names of types and methods. **Informative:** exact Rust signatures (lifetimes, generic bounds), which may be refined during implementation as long as the behavior stays the same. A change of normative behavior raises the major version of the crates (Section 16).

## Contents

1. Crates
2. Quick Start
3. Compiling
4. Configuring a VM
5. Host Modules
6. Loading Bundles
7. Calling Scripts
8. The Scheduler, Tasks, and Events
9. Asynchronous Host Operations
10. Values, Handles, and Roots
11. Garbage Collection and Memory
12. Time
13. Hot Reload
14. Guarantees for Hosts
15. Targets: Native and `wasm32`
16. Versioning
17. The Conformance Host
18. Decisions

---

## 1. Crates

| Crate | Contents | `wasm32` |
| :--- | :--- | :--- |
| `athena-syntax` | Lexer, parser, AST, formatter | yes |
| `athena-compiler` | Resolver, type checker, code generator, `.athasm` assembler and disassembler | yes |
| `athena-vm` | `Vm`, heap, GC, scheduler, verifier, host API of this document | yes |
| `athena-std` | Native parts of the standard library and their registration (`STDLIB.md`) | yes, except `std.fs`, `std.io`, `std.env`, and the real clock |
| `athena-derive` | `#[derive(FromAthena, IntoAthena)]` and `#[athena::extern_class]` | — |
| `athena-cli` | The `athena` command | native only |
| `athena-conformance` | The conformance runner and `chost` (`CONFORMANCE.md`) | native only |

A host that only runs bundles built ahead of time depends on `athena-vm` and `athena-std`. A host that compiles sources at runtime (an editor, a watch mode, a hot-reloading game server) also depends on `athena-compiler`. The VM never depends on the compiler.

---

## 2. Quick Start

```rust
use athena_compiler::{Compiler, CompileOptions, SourceSet};
use athena_vm::{Vm, VmConfig, HostModule, Args, VmStatus};

fn main() -> anyhow::Result<()> {
    // 1. Declare the host module: Rust implementations of the module's @extern items.
    let mut game = HostModule::new("host.game");
    game.function("log", 10, |ctx, text: &str| {
        println!("[script] {text}");
        Ok(())
    });

    // 2. Compile the scripts against the declarations of the modules this host offers.
    let compiler = Compiler::new(CompileOptions::embedded(["std.math", "host.game"]));
    let sources = SourceSet::from_dir("scripts")?;
    let bundle = compiler.compile(&sources).map_err(|d| anyhow::anyhow!("{d}"))?;

    // 3. Configure the VM, register the modules, and load the bundle.
    let mut config = VmConfig::new(/* hash_seed */ 0);
    config.heap_limit = 64 * 1024 * 1024;
    let mut vm = Vm::new(config);
    athena_std::register(&mut vm, ["std.math"])?;
    vm.register(game)?;
    vm.load(&bundle)?;

    // 4. Call a hook.
    match vm.call("quests.reward", "grant_quest_reward", Args::from((42_i64, 100_i64)), 50_000)? {
        VmStatus::Done(value) => println!("result: {value:?}"),
        VmStatus::Suspended(task) => println!("still running as {task:?}"),
        VmStatus::Trapped(trap) => eprintln!("{trap}"),
    }
    Ok(())
}
```

---

## 3. Compiling

### 3.1 Inputs

- **`SourceSet`:** the project's `.ath` files with their paths relative to the project root, plus the parsed `athena.toml`. `SourceSet::from_dir` reads a directory; `SourceSet::from_memory` takes `(path, text)` pairs, for editors and browsers.
- **`CompileOptions`:**

| Field | Default | Meaning |
| :--- | :--- | :--- |
| `allowed_modules` | — (required) | `std` and host modules the target host registers; importing another is `E2102` |
| `host_declarations` | none | `.ath` declaration files of host modules (`host.game`), as in `conformance/host_modules/` |
| `release` | `false` | Removes `assert` (bundle flag bit 0) |
| `debug_info` | `true` | Local names for debuggers (bundle flag bit 1) |
| `format` | latest supported | Target bundle format (`BYTECODE.md` Section 15.2) |
| `tests` | `false` | Keeps `@test` functions and mocks, as `athena test` does |
| `previous` | none | A previous `SourceSet` or bundle, for the hot reload checks of `athena check --previous` (`E63xx`) |

`CompileOptions::standalone()` and `CompileOptions::embedded(modules)` give the two usual configurations.

### 3.2 Outputs

`compiler.compile(&sources)` returns either a `Bundle` (with its warnings) or `Diagnostics`, a list of `Diagnostic` values with the fields of `DIAGNOSTICS.md` Section 1, sorted as in its Section 3.2. `Diagnostics` implements `Display` with the human format and `to_json_lines()` with the JSON format. `Bundle::to_bytes()` and `Bundle::from_bytes()` convert to and from `.athc`.

### 3.3 Incremental Compilation

`compiler.check(&sources)` runs every phase except code generation. Implementations may cache per-module results between calls; caching must never change the diagnostics or the bundle bytes.

---

## 4. Configuring a VM

`VmConfig::new(hash_seed)` is the only constructor: the hash seed is mandatory (SPEC Section 15). Every other field has a default.

| Field | Default | Meaning |
| :--- | :--- | :--- |
| `hash_seed` | — (required) | Seed of `Hashable.hash()` and of `Dict` / `Set` tables |
| `heap_limit` | 256 MiB | Limit of live estimated bytes (`BYTECODE.md` Section 9); exceeding it raises `OutOfMemory` |
| `max_frame_depth` | 512 | Frames per task; exceeding it raises `StackOverflow` |
| `fuel_policy` | `FuelPolicy::Trap` | Behavior on fuel exhaustion (SPEC Section 15) |
| `gc_threshold` | 1 MiB | Allocated estimated bytes between two automatic incremental GC steps |
| `gc_step_budget` | 1 000 | Work units of one automatic GC step |
| `capabilities` | none | `Capability::Reflect`, `Capability::ReflectPrivate` |
| `time_source` | `TimeSource::Manual` | Section 12 |
| `print` | discards output | `Box<dyn FnMut(&str)>` receiving each `print` call's text, without the newline |
| `max_tasks` | 10 000 | Live tasks; `spawn` beyond it raises `OutOfMemory` |

GC parameters never change observable behavior (GC timing is unobservable); they only trade latency for throughput.

---

## 5. Host Modules

### 5.1 Declaration and Implementation

A host module has two halves:

- its **declaration**, an ordinary `.ath` file of `@extern` items (SPEC Section 15), given to the compiler;
- its **implementation**, a `HostModule` registered on the VM, with one Rust implementation per `@extern` item.

`vm.register(module)` must happen before `vm.load`. At load time, the VM checks that every extern required by the bundle is implemented with an identical signature (`E7501`, `E7502`) and that every required module is registered (`E7503`).

### 5.2 Functions

```rust
let mut m = HostModule::new("host.game");

// Synchronous extern: base cost 10 (BYTECODE C(extern)) plus the declared cost.
m.function("find_player", 5, |ctx, id: i64| -> Result<Option<PlayerHandle>, Trap> {
    Ok(ctx.host::<World>().player(id).map(|p| p.handle()))
});

// Declared cost proportional to the input: a closure computing the cost from the arguments.
m.function_with_cost("broadcast", |text: &str| 2 + text.len() as u64 / 64, |ctx, text: &str| {
    ctx.host::<World>().broadcast(text);
    Ok(())
});

// Readonly argument: a ConstRef, which offers no mutating method.
m.function("count_items", 3, |ctx, items: ConstRef<ListRef<i64>>| Ok(items.len(ctx) as i64));
```

- The signature registered is derived from the closure's Rust types through `FromAthena` / `IntoAthena` (Section 10); the VM compares it with the declaration at load time.
- An implementation returns `Result<T, Trap>`: `Err(trap)` raises that trap in the calling task, at the `CallExtern` instruction. An Athena `Result` return type is a Rust `Result` **inside** the `Ok`: `Ok(Err(e))` returns `Err(e)` to the script.
- A host function must not panic. A panic is caught at the boundary and turned into `VmTrap::InvalidArgument` with the message `host panic in <name>`; the VM stays usable. (On `wasm32` without unwinding, a panic aborts: hosts must not rely on this.)
- **`ctx: &mut HostCtx`** gives access to the host state (`ctx.host::<T>()`, set with `vm.set_host_data(value)`), to script values received in arguments, and to re-entrant calls (Section 7.4).
- `@extern const` values are registered with `m.constant("TICK_RATE", 20.0_f64)` and read once at load.

### 5.3 Extern Classes

```rust
#[athena::extern_class("host.game.PlayerHandle")]
struct PlayerHandle { id: PlayerId }

let mut players = m.class::<PlayerHandle>("PlayerHandle");
players.method("get_name", 2, |ctx, this: &PlayerHandle| Ok(ctx.host::<World>().name(this.id)));
players.method_let("give_gold", 5, |ctx, this: &mut PlayerHandle, amount: i64| {
    Ok(ctx.host::<World>().give_gold(this.id, amount))        // Result<(), Error> to the script
});
players.on_release(|ctx, this: PlayerHandle| ctx.host::<World>().forget(this.id));
```

- An extern class value is a **generational key** into a host table owned by the VM. `vm.insert_extern(value) -> ExternHandle<T>` creates a key; `vm.remove_extern(handle)` destroys the host object, so every script handle to it becomes stale (`StaleHandle` on use, `is_alive()` returns `false`).
- `method` registers a `self` method, `method_let` a `let self` method; the VM checks that the kind matches the declaration.
- `on_release` is called after the GC collects the last script reference to a live handle. It is called outside of any script execution, between two calls of the host to the VM, in collection order; it may not call into the VM.
- **Generic extern classes:** a method of a generic class receives its descriptors as `ctx.descriptor(k)`; `ctx.call_witness(descriptor, "compare", args)` calls a trait method of a type argument (SPEC Section 15).

### 5.4 Standard Library Modules

`athena_std::register(&mut vm, modules)` registers the native parts of the given `std` modules. `athena_std::STANDALONE` lists the modules of standalone mode. Modules implemented entirely in Athena (most of `std.collections`, `std.text`, `std.json`) are part of the compiler's standard sources and need no registration.

---

## 6. Loading Bundles

- `vm.load(&bundle) -> Result<(), LoadError>` runs the checks of `BYTECODE.md` Section 13, then makes the bundle's modules callable. `LoadError` carries one `E7xxx` code and a bytecode position (`DIAGNOSTICS.md` Section 14). A failed load changes nothing.
- Loading initializes module state (`Global.init`) and reads `@extern const` values. It runs no script code: there are no module initializers.
- A VM loads **one** bundle. Replacing modules later is a hot reload (Section 13). Loading a second bundle into a VM that already has one is an error (`LoadError::AlreadyLoaded`); a host that wants isolated script sets creates several VMs.

---

## 7. Calling Scripts

### 7.1 Resolving a Function

`vm.function("quests.reward", "grant_quest_reward") -> Result<FnRef, LookupError>` finds a `@public` module-level function (a hook) and checks that it exists. A `FnRef` is resolved by name at each call, so after a hot reload it calls the new version. Calling a non-`@public` function is impossible.

### 7.2 Arguments and Results

- `Args` is built from a tuple of values implementing `IntoAthena`, or pushed one by one (`Args::new().push(x).push_let(handle)`).
- A `let` parameter of a hook (always a reference type, SPEC Section 1) receives a handle with `push_let`; the script's mutations are visible through the handle after the call, and nothing is written back.
- The VM checks arguments against the hook's signature before running anything: a mismatch is `CallError::Signature`, not a trap, and consumes no fuel.
- The result is a `Value` (Section 10), converted with `value.get::<T>(&vm)`.

### 7.3 `vm.call`

`vm.call(module, function, args, fuel) -> Result<VmStatus, CallError>` creates a task for the call and **runs it immediately**, before any queued task, with the given fuel budget, until it finishes, traps, or suspends.

| Status | Meaning |
| :--- | :--- |
| `VmStatus::Done(value)` | The function returned; for a hook returning `void`, `value` is `void` |
| `VmStatus::Trapped(trap)` | The task stopped with a trap (`Trap` holds the kind, message, and stack trace); the VM stays usable |
| `VmStatus::Suspended(task)` | The function is `async` and is waiting (an async extern, `sleep`, a `join`), or the budget ran out under `FuelPolicy::Yield`. The task stays in the scheduler, continues during later `vm.run_tasks`, and its result arrives as `VmEvent::TaskFinished(task, value)` or `VmEvent::TaskTrapped(task, trap)` |

- Under `FuelPolicy::Trap`, running out of fuel gives `Trapped(FuelExhausted)`.
- Tasks spawned during the call are only enqueued (SPEC Section 13); they run at the next `vm.run_tasks`.
- `vm.call_fn(&fn_handle, args, fuel)` calls a function value received from a script (a callback) with the same rules.

### 7.4 Re-Entrant Calls

Inside a host function, `ctx.call(module, function, args)` and `ctx.call_fn(&handle, args)` call back into the script synchronously:

- they run in the **same task**, on top of the current frames, and share the remaining fuel of the current budget;
- they always use `FuelPolicy::Trap`, and any suspension inside them raises `SuspendAcrossHostBoundary` (SPEC Section 13);
- a trap inside them returns `Err(trap)` to the host function, which usually propagates it with `?`; the trap's stack trace includes the host frame, marked as such.

`vm.call` itself cannot be used from a host function (the `Vm` is mutably borrowed); `ctx` is the only re-entry path.

---

## 8. The Scheduler, Tasks, and Events

### 8.1 `vm.run_tasks`

`vm.run_tasks(fuel) -> RunReport` performs one **scheduler pass**:

1. It wakes the tasks whose `sleep` deadlines have passed on the time source, in deadline order, ties in the order they started sleeping, and appends them to the run queue.
2. It runs queued tasks in FIFO order. Each task runs until it finishes, traps, or suspends; under `FuelPolicy::Yield`, a task that exhausts the budget is suspended at its next safepoint and moved to the **front** of the queue, so it is the first to continue at the next pass.
3. It stops when the queue is empty or the budget is spent. Tasks that become runnable during the pass (spawned, resumed, woken by `join`) are appended and run in the same pass if budget remains.

`RunReport` holds `fuel_used`, `tasks_run`, and `runnable`, the number of tasks still queued. The budget is shared by all tasks of the pass, in order: this is what makes a pass deterministic.

### 8.2 Events

`vm.drain_events() -> impl Iterator<Item = VmEvent>` returns the events emitted since the last drain, in emission order:

| Event | Emitted when |
| :--- | :--- |
| `TaskFinished(task, value)` | A task that the host knows (returned by `Suspended`) finishes; tasks spawned by scripts are reported only if the host asked with `vm.watch(task)` |
| `TaskTrapped(task, trap)` | Any task traps, including spawned ones (SPEC Section 13) |
| `TicketCancelled(ticket)` | A task waiting in an async extern is cancelled (Section 9) |
| `OnReloadTrapped(module, trap)` | An `@on_reload` function traps (Section 13) |

Events are kept until drained; a host that never drains them keeps them in memory, counted in no limit. Hosts should drain once per tick.

### 8.3 Task Handles

`TaskId` values identify tasks. `vm.cancel(task)` cancels a task with the semantics of `task.cancel()` (SPEC Section 13): it unwinds through `defer` / `errdefer` at the next `run_tasks`, charged to that pass's fuel. `vm.task_state(task)` returns `Queued`, `Sleeping`, `Waiting`, `Finished`, or `Unknown`.

---

## 9. Asynchronous Host Operations

```rust
m.async_function("ask", 10, |ctx, prompt: &str| -> Result<Ticket, Trap> {
    let ticket = ctx.new_ticket();
    ctx.host::<Ui>().open_dialog(ticket, prompt);     // the host remembers the ticket
    Ok(ticket)
});

// Later, typically in the host's event loop:
vm.resume(ticket, Value::from(3_i64))?;
```

- An async extern's implementation starts the operation and returns a `Ticket`. The calling task is suspended at the `CallExtern` instruction; the call returns control to the host (`Suspended` for `vm.call`, end of the task's turn for `run_tasks`).
- `vm.resume(ticket, value)` completes the operation: the value is checked against the declared return type (`ResumeError::Type` otherwise, and the task stays suspended), the task is appended to the run queue, and it continues at the next `run_tasks`. `resume` runs no script code.
- `vm.fail(ticket, trap)` completes the operation with a trap raised in the task at the `CallExtern` instruction.
- **Cancellation:** if the waiting task is cancelled (`task.cancel()`, `with_timeout`, `Task.race`, or `vm.cancel`), the VM emits `TicketCancelled(ticket)` **before** unwinding the task. A later `resume` or `fail` on that ticket returns `ResumeError::Cancelled` and has no effect.
- A ticket completed twice gives `ResumeError::AlreadyCompleted`; an unknown ticket `ResumeError::Unknown`.
- Tickets are numbered in creation order within a VM, starting at 1, so a replayed session produces the same tickets.

---

## 10. Values, Handles, and Roots

### 10.1 `Value`

`Value` is the opaque representation of a script value seen from Rust. It is valid **only during the call or callback in which it was obtained**: the borrow checker ties it to `&Vm` or `&HostCtx`. Converting it with `get::<T>()` copies value types and gives handles for reference types (the table of SPEC Section 15).

### 10.2 Conversions and Derives

```rust
#[derive(FromAthena, IntoAthena)]
#[athena(type = "quests.herbs.Herb")]
struct Herb { name: String, weight: f64 }

#[derive(FromAthena, IntoAthena)]
#[athena(type = "quests.herbs.HerbKind")]
enum HerbKind {
    #[athena(discriminant = 10)] Common,
    #[athena(discriminant = 20)] Rare { glow: f64 },
}
```

- Struct fields are matched **by name**, enum variants **by discriminant**, as in hot reload (SPEC Section 15). Fields the Rust type lacks are an error at registration if the Rust type is used in an extern signature, so mismatches are found at load, not at run time.
- Conversions are checked against the script type's descriptor at load (as part of `E7502`).

### 10.3 Reference Handles

`ListRef<T>`, `DictRef<K, V>`, `SetRef<T>`, `ObjRef<T>`, `CellRef<T>`, `FnHandle`, `TaskHandle<T>`, `GenHandle<T>`, and `WeakHandle<T>` are handles to heap objects. Their methods take the `HostCtx` (or `&mut Vm`) explicitly, because the heap lives in the VM: `list.push(ctx, 3)?`, `obj.get_field::<f64>(ctx, "weight")?`. Mutations through handles follow the language rules: copy-on-write for records, structural versions for iterators (a host mutation during a script `for` raises `ConcurrentModification` in the script), and costs charged to the current budget as if the script had done them.

`ConstRef<T>` wraps any of them and exposes only reading methods.

### 10.4 Roots

A handle obtained during a call is valid only for that call. To keep an object longer, the host roots it: `let root: Root<ListRef<i64>> = list.root(ctx);`. A `Root` keeps the object alive until it is dropped (RAII), is `'static`, and can be stored in host structures; `root.get(&vm)` gives the handle back. Roots are counted in `vm.stats()`; the GC never moves objects, so a root never needs updating.

`WeakHandle<T>` (`handle.downgrade(ctx)`) keeps a generational key without keeping the object alive; `weak.get(&vm)` returns `None` once it is collected.

---

## 11. Garbage Collection and Memory

- The GC is incremental and runs automatically after every `gc_threshold` allocated estimated bytes, in steps of `gc_step_budget` work units, during script execution. GC work consumes **no fuel** and is not observable by scripts.
- `vm.gc_step(budget)` performs one step on demand (typically at the end of a game tick); `vm.collect()` performs a full collection.
- `vm.stats()` returns `heap_bytes` (live estimated bytes), `peak_heap_bytes`, `objects`, `roots`, `tasks`, and `gc_cycles`.
- Exceeding `heap_limit` raises `OutOfMemory` in the allocating task. Before raising it, the VM runs a full collection, so the limit applies to live data, not to garbage waiting for collection. That collection does not change fuel, so `OutOfMemory` is deterministic.

---

## 12. Time

| `TimeSource` | Behavior |
| :--- | :--- |
| `Manual` (default) | Starts at `0.0`; advanced only by `vm.advance_time(seconds)` |
| `Real` | Monotonic clock of the platform, read at each `run_tasks` and `now()` call; native standalone only, not deterministic |
| `Custom(Box<dyn FnMut() -> f64>)` | The host provides the time; it must be monotonic |

`vm.advance_time(seconds)` only moves the clock (a negative or non-finite value is an error); sleeping tasks wake at the next `run_tasks`. A replay that calls `advance_time` and `run_tasks` identically reproduces the session.

---

## 13. Hot Reload

```rust
let new_bundle = compiler.compile(&sources_after_edit)?;
match vm.reload(&new_bundle, /* fuel for @on_reload */ 100_000) {
    Ok(report) => println!("reloaded {} modules, migrated {} objects", report.modules.len(), report.migrated),
    Err(e) => eprintln!("reload rejected: {e}"),     // the VM is untouched
}
```

- `vm.reload(&bundle, fuel)` is allowed only between two calls (never from a host function). It loads the bundle's changed modules (those whose `version_id` differs), verifies them, computes the migration plan, and applies it in one pass (`BYTECODE.md` Section 14).
- Rejection returns `ReloadError` with an `E63xx` code (migration), an `E7xxx` code (verification), or `E7501`–`E7503` (externs); nothing has changed.
- After the pass, the `@on_reload` functions run, each in its own task, before `reload` returns; they share the given fuel budget in order. A trap in one of them is reported as `OnReloadTrapped` and does not undo the reload.
- `ReloadReport` lists the reloaded modules, the number of migrated objects, and the rehashed collections.
- Roots and weak handles held by the host survive the reload and see migrated objects.

---

## 14. Guarantees for Hosts

1. **No undefined behavior and no panic** from any bundle, any script, or any sequence of API calls; every failure is a `Result` or a trap.
2. **Determinism:** two VMs with the same `VmConfig`, the same registered modules (with the same behavior and declared costs), the same bundle, and the same sequence of API calls with the same arguments produce the same results, events, fuel, tickets, and memory statistics, on native and `wasm32` targets.
3. **Isolation:** a VM touches nothing outside itself except through the host functions registered on it; two VMs share nothing.
4. **Bounded work:** every API call that runs script code is bounded by a fuel budget, except `on_release` callbacks and GC steps, which run no script code.
5. **Usability after traps:** a trap stops one task; the VM, its other tasks, and its module state remain usable.

What the host must guarantee in return: host functions are deterministic if the session must replay, do not panic, and do not keep `Value`s or unrooted handles beyond a call.

---

## 15. Targets: Native and `wasm32`

- The API is the same on both targets. `athena-vm` uses no threads, no system time, and no platform math library (`libm` is used for every transcendental function).
- On `wasm32`, the host is the Rust code compiled to WebAssembly together with the VM (for example a browser client written in Rust). The VM is not exposed directly to JavaScript in v1; a host that needs JavaScript calls wraps its own functions with `wasm-bindgen`.
- `athena-compiler` also builds for `wasm32`, so a browser editor can compile scripts without a server.

---

## 16. Versioning

- The crates follow semantic versioning. A change of normative behavior of this document, or of the Rust API in an incompatible way, is a major version.
- The crate version is independent of the language version and of the bundle format. Each release states the language versions its compiler accepts, the formats it emits, and the formats its VM loads (`BYTECODE.md` Section 15).
- `athena_vm::FORMAT` and `athena_compiler::LANGUAGE` give these versions at runtime.

---

## 17. The Conformance Host

The conformance host of `CONFORMANCE.md` Section 7 is implemented with this API only, in `athena-conformance`, as a reference example of embedding:

| `chost` item | Implementation |
| :--- | :--- |
| `class Counter` | `#[athena::extern_class] struct Counter { value: i64 }` in the VM's extern table |
| `make_counter(start)` | `vm.insert_extern(Counter { value: start })` |
| `destroy(counter)` | `vm.remove_extern(handle)` |
| `async ask(prompt)` | Records `(prompt, ticket)` in a FIFO list; the script step `answer` calls `vm.resume`, `expect-cancelled` checks the `TicketCancelled` events |
| `log(text)` | Prints `host: <text>` through the `print` sink |
| `call_hook(name, value)` | `ctx.call(module_of_test, name, (value,))` (re-entrant call) |

Each tick of the host script is one `vm.run_tasks(budget)` followed by `vm.drain_events()`, then the next script step. `reload <dir>` compiles the directory with `athena-compiler` and calls `vm.reload`.

---

## 18. Decisions

1. **`vm.call` runs immediately**, ahead of queued tasks; an `async` hook or a yield returns `Suspended(task)` with a `TaskId`, and its result arrives as an event. (SPEC Section 15 calls this value a ticket; v1.6 is corrected to `Suspended(task)`.)
2. **A task that yields on fuel goes to the front of the queue**, so a long task keeps its place instead of being overtaken by every other task.
3. **One bundle per VM**; script sets that must be isolated use several VMs.
4. **Host panics are caught** and become `InvalidArgument` traps on native targets; on `wasm32` they abort.
5. **`OutOfMemory` is checked after a full collection**, so it depends only on live data and stays deterministic.
6. **`on_release` runs between host calls**, never during script execution, and cannot call the VM.
7. **No JavaScript API** in v1: `wasm32` hosts are Rust programs.
8. **Tickets and task identifiers are numbered in creation order**, so replays reproduce them.
9. Struct fields cross the boundary by name and enum variants by discriminant, as in hot reload.