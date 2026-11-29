# Proposal: a minimal shared WASI profile (v0)

**Status: PROPOSAL — awaiting owner ratification.**
This document is not a contract, not a ratified decision, and not an ABI
version. It exists so the owner, `cml` and `sens` can argue about one concrete
text instead of three implicit ones. Nothing here may be quoted as authority
until the owner ratifies it in an explicit decision.

The machine-readable half of this proposal lives in
`wsm-os-target/src/wasi.rs` and its generated projections `wasi-profile.lisp`
and `wasi-profile.json`. The status string below is carried by both the prose
and the projections, and a test requires them to agree:

`proposal-awaiting-owner-ratification`

**Коротко (ук).** Це пропозиція, не рішення. Мінімальний профіль v0 дозволяє
рівно три імпорти `wasi_snapshot_preview1`: `fd_write`, `fd_read`,
`proc_exit`. `args_get`, `environ_get`, `clock_time_get`, `random_get`
відкладені явно, з аргументами. Файлова система, мережа, потоки й сигнали
заборонені. Хост перевіряє модуль механічно — з його import section, а не з
назви чи етикетки. Ратифікує власник; репозиторій лише пропонує.

## 1. The gap issue #39 names

`cml` generates WASI modules (experimental WASI Preview 1 backend, `cml#700`).
`sens` wants to run witnesses under WASI (`sens#6354`). `wsm-lazarus` cannot
produce WASI modules at all on its pinned toolchain. Each repository currently
decides on its own which WASI imports a module may use, so a module emitted by
one cannot be trusted — or even loaded — by another. Issue #39 asks three
questions: what minimal profile `cml` accepts, what `sens` witnesses actually
need, and whether this repository should fix the profile for everyone.

This document is an attempt at the third answer, written so that the first two
can be answered against something concrete.

## 2. The measured fact this proposal does not re-measure

Free Pascal 3.2.2 (Ubuntu 24.04) has no WebAssembly target at all: both
`wasm32-wasi` and `wasm32` are refused, while the native reference build works.
That is a measurement taken in `juv4uk/wsm-lazarus`, workflow
`wasi-target-probe`, PR #1095 (merged), and reported in
`juv4uk/wsm-target-contract#39`. **It was not measured here, and this proposal
makes no claim about any FPC version other than the one that was probed.**
Its only consequence for this document: no FPC conformance fixture is part of
v0, and FPC cannot be used to cross-check the profile today.

## 3. Module shape

| Property | v0 value |
| :--- | :--- |
| Module kind | core WebAssembly module (layer 0), binary version 1 |
| WASI version | **WASI Preview 1**, imports from `wasi_snapshot_preview1` |
| Entry point | exported function `_start`, called once by the host |
| Memory | exported memory named `memory` |
| Start section | forbidden — the host runs `_start` after it has bound stdio |
| Import kinds | function imports only (no imported memory, table or global) |
| Component model (`wasi:cli`, WIT worlds) | deferred, see below |

### Why not the `wasi:cli` component model yet

1. **Nothing in v0 needs it.** The component model earns its cost through typed
   interfaces, resource handles and cross-language composition. v0 allows no
   resource-bearing import at all: three functions, integers and linear memory.
   A component would be a heavier envelope around the same three calls.
2. **Every host we have can load a Preview 1 core module today.** wasmtime,
   wasmer, Node and a browser `WebAssembly.instantiate` all take a core module;
   a component needs a component-aware runtime plus a canonical-ABI adapter. The
   `sens` browser gate would have to ship that adapter before it could run a
   single witness.
3. **The check in §7 gets harder, not easier.** A core module's import section
   is a flat list of `(module, name, kind)` triples that any host can enumerate
   in tens of lines. A component's imports are typed WIT worlds: verifying "this
   component declares no filesystem capability" requires a component-model
   decoder, and the surface to get wrong is much larger.
4. **The producer side is experimental, not stable.** `cml#700` is an
   experimental Preview 1 backend; asking it to also emit components would move
   the profile ahead of the only emitter we have.

The profile is written so this is reversible: the *policy* (which capabilities
are allowed) is stated independently of the encoding, and each allowed import
maps 1:1 onto `wasi:cli/stdout`, `wasi:cli/stdin` and `wasi:cli/exit` later. A
future v1 can re-express the same policy as a WIT world without renegotiating
what a module is allowed to observe.

## 4. Allowed imports

Three imports, one each for the three things an exchangeable module must be able
to do: read its input, write its result, report a status.

| Import | Verdict | What it lets the module observe |
| :--- | :--- | :--- |
| `fd_write` | allowed | Writes bytes to a host-owned descriptor. The module can only push bytes out; it learns nothing about the host beyond the success/failure count the call returns. |
| `fd_read` | allowed | Reads bytes from a host-owned descriptor. This is the only input channel: the module observes exactly the bytes the host chose to hand it. |
| `proc_exit` | allowed | Terminates with an exit status the module picks. It observes nothing; it publishes one integer. |

### `fd_write` — allowed

The only channel by which a witness can produce a verdict. Without it a module
can compute but not report, and the host would have to infer the result from a
trap, which conflates "the witness failed" with "the module is broken".
Observation surface: none beyond the descriptor's write result. Host duty: v0
permits writes to fd 1 and fd 2 only; a write to fd 0 must be refused by the
host, not by the profile.

### `fd_read` — allowed

Without input a module is a constant function, and an exchangeable module is
worthless. `fd_read` on fd 0 is how a host feeds a program, a witness input or
a serialized argument list. Observation surface: the byte stream the host
deliberately supplies — a stream the host controls completely, which is exactly
the property we want. Host duty: v0 permits reads from fd 0 only.

### `proc_exit` — allowed

A host must be able to distinguish "module finished and said 0" from "module
finished and said 1" from "module trapped". A trap is not a verdict: it carries
no status and may be a runtime bug. `proc_exit` also lets a module stop before
it would otherwise trap, which is the difference between a failed witness and a
broken module. Observation surface: one integer the module itself chooses.

## 5. The four imports the owner asked about

Preview 1 pairs two of these with a size query that a module cannot avoid
calling: `args_get` is unusable without `args_sizes_get`, and `environ_get`
without `environ_sizes_get`. A profile cannot admit one half of a pair, so each
verdict below covers the pair.

| Import | Verdict | What it lets the module observe |
| :--- | :--- | :--- |
| `args_get` | deferred | The host's own argv: paths, flags and any secret the host was invoked with. |
| `args_sizes_get` | deferred | The shape of that argv: how many arguments and how many bytes. |
| `environ_get` | deferred | The host's whole environment: `HOME`, `PATH`, proxies, tokens, CI metadata. |
| `environ_sizes_get` | deferred | The shape of that environment: how many variables and how many bytes. |
| `clock_time_get` | deferred | Wall-clock time, which differs on every run. |
| `clock_res_get` | deferred | The host clock's resolution, which is a property of the host machine. |
| `random_get` | deferred | Host entropy, which differs on every run and cannot be predicted by the host. |

### `args_get` (+ `args_sizes_get`) — against, deferred

**For:** argv is the conventional way to pass parameters, and a witness that
takes a file name would be simpler with it than with an ad-hoc stdin format.
**Against:** it hands the module the *host's* invocation, not a value the host
composed for the module. That is ambient authority: `--out=/tmp/x`,
`--config=/etc/secret` and anything else the host was launched with become
readable and exfiltratable through `fd_write`. Everything argv would carry can
be carried on stdin, where the host decides the exact bytes. `args_sizes_get`
is deferred with it for the same reason and no separate argument: it exists only
to size the buffer `args_get` fills. Deferred, not prohibited, because a real
need may appear once `sens#6354` states its witness inputs; if it does, the
answer is a documented stdin framing, and only then a profile change.

### `environ_get` (+ `environ_sizes_get`) — against, deferred (recommend never)

**For:** the usual argument is configuration and locale.
**Against:** the environment is the single worst observation channel we could
admit. It carries credentials, proxies, `HOME`, `PATH`, locale and CI metadata,
and the module can read all of it with one call and ship it out with `fd_write`.
It is also not part of the module's input set: a run is reproducible only if
the inputs are the bytes on stdin. `environ_sizes_get` is deferred with it
because it is the same channel in miniature: the *shape* of the environment
already leaks how many variables and bytes the host carries. This proposal recommends that `environ_get`
never enter this profile, not even in a later revision; a host that needs to
pass configuration should pass it on stdin, framed by whoever defines the
framing.

### `clock_time_get` (+ `clock_res_get`) — against, deferred

**For:** timing-sensitive witnesses, timeouts, and any program that prints a
timestamp.
**Against:** it is the first genuinely non-deterministic import. The same module
over the same stdin produces different bytes on two runs, so the evidence cannot
be replayed, diffed or compared byte-for-byte — which is precisely the property
the owner's reproducibility rules require of evidence. `clock_res_get` is deferred with it: the resolution is a
property of the host machine, so two hosts would report different values for the
same module. If a witness truly needs a clock, the honest form is a host-pinned
epoch supplied as an input, not a host-clock read; that is a v1 question with its
own argument, not a v0 default.

### `random_get` — against, deferred

**For:** tests that need distinct inputs, and any program that seeds a generator.
**Against:** same determinism objection, plus two more. Entropy is
capability-like: a value whose unpredictability the host must actually be able
to guarantee, and a host that cannot (a browser gate, a constrained runtime)
must either lie or fail. And a deterministic test that needs variation can take
a seed on stdin, which keeps the run reproducible from the seed alone.

## 6. What a module must not do

| Family | Refused because |
| :--- | :--- |
| Filesystem | The module would observe and mutate host state that is not part of the exchange. A run would depend on files outside the module and the input bytes. |
| Network | Same, plus non-determinism and an exfiltration channel. A witness must not be able to reach anything. |
| Threads and signals | Execution order becomes unobservable, so byte-exact replay of a run is lost; and a spawned thread escapes the host's single-entry-point accounting. |
| Clocks and timers | Non-determinism: two runs over the same input disagree. |
| Randomness | Non-determinism, plus a capability the host may not be able to honour. |
| Polling (`poll_oneoff`) | Exposes subscriptions over clocks and descriptors; it is a scheduler and a timer surface in one call. |
| Process control (`proc_raise`, `sched_yield`) | Signals and scheduler hints change the run for reasons the module's inputs do not explain. |

Why these and not others: **determinism** (same module, same stdin bytes, same
stdout bytes, same exit status — every time), **no ambient authority** (a module
observes only what the host deliberately handed it: stdin bytes and its own
address space), and the owner's **reproducibility rule** for evidence (a claim
must be re-derivable from its inputs; a module that can read the host's clock,
files or network cannot be). These are one rule seen from three sides, and it is
the same rule that keeps this repository's projections byte-comparable.

Note what this list cannot do: it is enforced from the import section, so it
covers imports only. `memory.grow`, instruction counts, trap behaviour and
execution time are not imports. v0 therefore also requires a host-side limit
(§9) and says plainly that the limit is host policy, not module shape.

## 7. How a host verifies conformance before running

Mechanically, from the binary. **A label is not evidence:** a file named
`*.wasi.wasm`, a `package.json` field, a build-system flag or a README claim
proves nothing. The host reads the module's own import section.

1. **Header.** Read the 8-byte preamble: magic `\0asm`, binary version 1. A
   component (layer byte 1) is rejected here — v0 shape is a core module.
2. **Sections.** Walk the section table (id, size, payload) to the import
   section (id 2) and to the export section (id 7). Unknown section ids make the
   module invalid; reject.
3. **Import entries.** For each entry, decode `module`, `name` and the
   descriptor kind:
   - `module` must equal `wasi_snapshot_preview1`. Any other namespace —
     `env`, `wsm`, a vendor name — is refused, whatever the field name is.
   - `name` must be in the allowed set: `fd_write`, `fd_read`, `proc_exit`.
   - everything else is refused, including the deferred names and names nobody
     has ever heard of. **Deferred is not a soft allow.**
   - descriptor kind must be function. An imported memory, table or global is a
     channel into host state and is refused.
4. **Start section (id 8).** Must be absent: the module may not run code before
   the host has bound stdio.
5. **Exports.** `memory` (a memory) and `_start` (a function) must be present.
   Without exported memory the host cannot place an iovec; without `_start`
   there is nothing to call.
6. **Signatures (should).** The three allowed imports must have their Preview 1
   signatures. Static validation and instantiation would reject a mismatch
   anyway, but a checker should not rely on the linker to enforce its own
   profile.
7. **Verdict.** Accept, or reject naming the first offending `(module, name)`
   in declaration order — deterministic, so it can be quoted in evidence.

Steps 3, 4 and 5 are the ones that matter, and step 3 is the whole of the
policy. The reference decision function for step 3 is
`wasi::check_module_imports` in this crate: it takes the already-decoded list of
`(module, name)` pairs and returns the first violation. **It deliberately does
not parse WebAssembly bytes** — decoding needs a parser, this package has no
dependencies and the owner's rules forbid adding one for a proposal. So the
division is: the host decodes (§7 steps 1, 2, 6), this crate states the verdict
rule (§7 step 3), and the JSON projection lets a host in another language do
both without reading Lisp.

The same rule is stated three ways — prose here, `wasi-profile.json` for
machines, `check_module_imports` for Rust hosts — and a test requires the prose
and the constants to agree, so the three cannot drift apart silently.

## 8. Machine-readable description

Generated from `wsm-os-target/src/wasi.rs`; do not edit by hand. Regenerate with
the commands in §10.

Allowed imports (v0):

<!-- wasi-profile:allowed-imports -->
fd_read
fd_write
proc_exit
<!-- /wasi-profile:allowed-imports -->

Deferred imports (named, not admitted):

<!-- wasi-profile:deferred-imports -->
args_get
args_sizes_get
clock_res_get
clock_time_get
environ_get
environ_sizes_get
random_get
<!-- /wasi-profile:deferred-imports -->

Prohibited imports (enumerated, so the set is exact and diffable):

<!-- wasi-profile:prohibited-imports -->
fd_advise
fd_allocate
fd_close
fd_datasync
fd_fdstat_get
fd_fdstat_set_flags
fd_fdstat_set_rights
fd_filestat_get
fd_filestat_set_size
fd_filestat_set_times
fd_pread
fd_prestat_dir_name
fd_prestat_get
fd_pwrite
fd_readdir
fd_renumber
fd_seek
fd_sync
fd_tell
path_create_directory
path_filestat_get
path_filestat_set_times
path_link
path_open
path_readlink
path_remove_directory
path_rename
path_symlink
path_unlink_file
poll_oneoff
proc_raise
sched_yield
sock_accept
sock_recv
sock_send
sock_shutdown
<!-- /wasi-profile:prohibited-imports -->

Host descriptor policy: readable fds `0`; writable fds `1` and `2`; any other
descriptor is refused by the host.

## 9. What stays out of scope in v0, and why

- **Memory limits, fuel, timeouts.** Not imports; an import-section check cannot
  see them. They are host configuration, and picking numbers now would be
  inventing a policy no consumer asked for.
- **The decoder itself.** Sharing one wasm section reader across hosts would be
  useful and is the obvious follow-up, but it needs a dependency decision in a
  zero-dependency package. Until then each host decodes and calls the rule.
- **What a witness means.** Expected output, tolerances and pass/fail belong to
  `sens`, not to the transport profile. v0 fixes bytes and a status, nothing
  semantic.
- **Host-side bindings.** How a host materializes fd 0/1/2, buffer sizes and
  whether stdout is line-buffered. v0 says which descriptors exist, not how.
- **Floating-point determinism** (NaN canonicalization, fused operations). A
  real reproducibility issue, a separate one, and not a WASI import question.
- **Cross-module linking, multi-module images, dynamic loading.** Out.
- **The component model.** Deferred with the argument in §3.
- **An FPC conformance fixture.** Impossible on the pinned compiler (§2). Not a
  gap in the profile; a gap in the toolchain.
- **Ratification.** Not ours to give.

## 10. Checks that guard this document

```bash
cargo test --workspace                                  # CI: fmt + all tests
cargo run -p wsm-os-target --example emit_wasi_profile > wasi-profile.lisp
cargo run -p wsm-os-target --example emit_wasi_profile -- --json > wasi-profile.json
bash scripts/check-wasi-profile.sh                      # projections + prose agreement
```

`wsm-os-target/tests/wasi_profile_test.rs` asserts that both committed
projections are byte-identical to what the constants render, that the three
marked regions in this document equal the three constant sets exactly (in both
directions, so adding an import without a justification row fails and adding a
row without an import fails), that every allowed and deferred import has exactly
one row in §4/§5, that the sets are sorted, duplicate-free and disjoint, that the
status is still `proposal-awaiting-owner-ratification`, and that the conformance
rule refuses deferred, prohibited, unknown and foreign-namespace imports.

## 11. Open questions before ratification

To the **owner**:

1. Does this repository own a WASI import profile at all, or does it stay a
   consumer of each repository's own policy? This document assumes the first.
2. Is `environ_get` refused permanently (as §5 recommends) or deferred like the
   rest?
3. Ratification form: an answer in #39, a new contract version, or a separate
   ratification file? v0 deliberately does not bump `CONTRACT_VERSION`.
4. `AGENTS.md` forbids new branches for agents; the proposal arrived on a branch
   and a pull request. Which rule governs — the standing ban, or an exception
   for proposals that must be reviewed before they touch `main`?

To **`cml`**:

5. Is the WASI Preview 1 backend (`cml#700`) a producer only, or must it accept
   third-party modules? (Issue #39, question 1.)
6. Does generated code read argv or the environment? If its entry convention
   passes argc/argv, the profile breaks for `cml` and must say so.
7. Does the emitted module export `memory` and `_start`, or does it use a custom
   entry export?

To **`sens`**:

8. What must a witness produce: stdout bytes, an exit status, or both? Is
   stdin-only input sufficient? (Issue #39, question 2.)
9. In the browser gate (`sens#6354`) there is no WASI host: which JavaScript
   shim provides `wasi_snapshot_preview1`, and will it run the same
   import-section check? The shim, not the profile, is the enforcer there.
10. Do any witnesses need a clock or a seed? If yes, the honest form is a
    host-supplied value as input, and this profile needs a framing decision.

## 12. Ratification

Nothing in this file is ratified. Until the owner answers §11, treat the profile
as a draft that `cml` and `sens` may argue against, quote for comparison, or
reject. The projections carry `(ratified . false)` and the status string above
so that no consumer can read this as a contract by accident.
