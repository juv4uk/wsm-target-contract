# Proposal: a minimal shared WASI profile (v0)

> **Ратифіковано власником 24.12.2026: лише рівень `witness`.** Запис:
> [`wasi-ratification.lisp`](../wasi-ratification.lisp). Це старше за твердження
> нижче про те, що нічого не ратифіковано, у частині `witness`. Рівень
> `collector`, відкладені імпорти й питання §13, яких запис не торкається,
> лишаються пропозицією. Заголовок і машинний стан профілю в цілому не
> змінено, бо в цілому він ще не ратифікований.

**Status: PROPOSAL — awaiting owner ratification.**
This document is not a contract, not a ratified decision, and not an ABI
version. It exists so the owner, `cml` and `sens` can argue about one concrete
text instead of three implicit ones. Nothing here may be quoted as authority
until the owner ratifies it in an explicit decision.

The profile has two **capability tiers**, `witness` and `collector`; §4
states both, §5–§6 justify the `witness` set, §7 justifies `collector` and says
what it keeps prohibited. A host checks a module against exactly one tier, and a
refusal names that tier.

The machine-readable half of this proposal lives in
`wsm-os-target/src/wasi.rs` and its generated projections `wasi-profile.lisp`
and `wasi-profile.json`. The status string below is carried by both the prose
and the projections, and a test requires them to agree:

`proposal-awaiting-owner-ratification`

**Коротко (ук).** Це пропозиція, не рішення. Профіль має два рівні
можливостей. Рівень `witness` дозволяє рівно три імпорти
`wasi_snapshot_preview1`: `fd_write`, `fd_read`, `proc_exit` — детермінізм за
побудовою. Рівень `collector` додає п'ять імпортів для читання одного дерева,
яке хост відкриває модулю наперед: `path_open` (лише читання),
`fd_prestat_get`, `fd_prestat_dir_name`, `path_filestat_get`, `fd_close`.
Детермінізм `collector` несе вхід: хост зобов'язаний записати хеш цього дерева
як частину свідчення, і результат `collector` порівнюваний лише за збігу
хеша. `args_get`, `environ_get`, `clock_time_get`, `random_get` відкладені явно
у `witness` і заборонені у `collector`. Запис у файлову систему, мережа,
потоки, сигнали й опитування заборонені в обох рівнях. Хост перевіряє модуль
механічно — з його import section, проти обраного ним рівня, а не з назви чи
етикетки; відмова називає рівень. Ратифікує власник; репозиторій лише
пропонує.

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
   interfaces, resource handles and cross-language composition. the `witness` tier allows no
   resource-bearing import at all: three functions, integers and linear memory.
   A component would be a heavier envelope around the same three calls.
2. **Every host we have can load a Preview 1 core module today.** wasmtime,
   wasmer, Node and a browser `WebAssembly.instantiate` all take a core module;
   a component needs a component-aware runtime plus a canonical-ABI adapter. The
   `sens` browser gate would have to ship that adapter before it could run a
   single witness.
3. **The check in §9 gets harder, not easier.** A core module's import section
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

## 4. Capability tiers

The profile has two tiers. A tier is an import policy the **host** selects; it
is not a label a module may assert about itself, and a module's own claim to be
a collector is not evidence of anything (§9).

| | `witness` | `collector` |
| :--- | :--- | :--- |
| What the module may do | read stdin, write stdout/stderr, exit | the same, **plus** read one tree the host preopened |
| Imports allowed | 3 | 8 (the `witness` three plus five) |
| Imports deferred | 7 | 0 |
| Imports prohibited | 36 | 38 |
| Determinism carried by | the profile, by construction | the **input**: the host records the hash of the preopened tree |
| Determinism argument | same module, same stdin bytes, same output — always | same module, same input bytes, **same tree hash**, same output |

The tiers are nested where they must be: the `witness` allowed set is a strict
subset of the `collector` allowed set, and the difference is exactly the five
names in §7. Every `witness` module is therefore also a valid `collector`
module; the converse is false, and that asymmetry is the point. Where the tiers
are *not* nested is the prohibited sets, and that is deliberate: the five names
`collector` promotes out of the `witness` prohibited set, and the seven names
`witness` merely defers but `collector` prohibits, both move in the direction of
a more explicit record rather than a quieter one.

Why a tier and not a weakened witness: a witness must replay byte-for-byte from
its input bytes alone, and `path_open` destroys that property however tightly the
call is restricted — the module observes host state that is not in the input.
Rather than let a filesystem-capable module call itself a witness, the profile
names the stronger capability, requires the host to record what it exposed, and
leaves `witness` exactly as it was.

**A refusal names the tier.** A module that declares a `collector`-only import
is refused under `witness`, and the refusal says so:

```text
witness tier refuses wasi_snapshot_preview1.path_open (prohibited)
```

The tier travels with the verdict: `wasi::classify_import_in(tier, module, name)`
takes it as an argument, the violation record carries it, and
`wasi::admitting_tier(module, name)` answers `collector` for `path_open` — so
"this needs a stronger tier" is a separate, checkable diagnosis from "refused
here". `wasi::classify_import` keeps its v0 signature and answers the `witness`
question, so a caller that never heard of tiers cannot silently acquire one.

## 5. Allowed imports — the `witness` tier

Three imports, one each for the three things an exchangeable module must be able
to do: read its input, write its result, report a status. These three are the
whole of the `witness` tier, and they are also the first three imports of the
`collector` tier (§7): a module that needs nothing else is a witness and should
be checked against `witness`, which is the weaker claim.

| Import | Verdict | What it lets the module observe |
| :--- | :--- | :--- |
| `fd_write` | allowed (witness, collector) | Writes bytes to a host-owned descriptor. The module can only push bytes out; it learns nothing about the host beyond the success/failure count the call returns. |
| `fd_read` | allowed (witness, collector) | Reads bytes from a host-owned descriptor. This is the only input channel: the module observes exactly the bytes the host chose to hand it. |
| `proc_exit` | allowed (witness, collector) | Terminates with an exit status the module picks. It observes nothing; it publishes one integer. |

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

## 6. The four imports the owner asked about

These four are the `witness` tier's deferrals. In `collector` they are not
deferred but **prohibited** — the deferral argument below is about a need that
has not been stated yet, and a collector has already stated its need (the tree),
so ambient authority and non-determinism stop being pending questions there
(§7).

Preview 1 pairs two of these with a size query that a module cannot avoid
calling: `args_get` is unusable without `args_sizes_get`, and `environ_get`
without `environ_sizes_get`. A profile cannot admit one half of a pair, so each
verdict below covers the pair.

| Import | Verdict | What it lets the module observe |
| :--- | :--- | :--- |
| `args_get` | deferred in `witness`, prohibited in `collector` | The host's own argv: paths, flags and any secret the host was invoked with. |
| `args_sizes_get` | deferred in `witness`, prohibited in `collector` | The shape of that argv: how many arguments and how many bytes. |
| `environ_get` | deferred in `witness`, prohibited in `collector` | The host's whole environment: `HOME`, `PATH`, proxies, tokens, CI metadata. |
| `environ_sizes_get` | deferred in `witness`, prohibited in `collector` | The shape of that environment: how many variables and how many bytes. |
| `clock_time_get` | deferred in `witness`, prohibited in `collector` | Wall-clock time, which differs on every run. |
| `clock_res_get` | deferred in `witness`, prohibited in `collector` | The host clock's resolution, which is a property of the host machine. |
| `random_get` | deferred in `witness`, prohibited in `collector` | Host entropy, which differs on every run and cannot be predicted by the host. |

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

## 7. The `collector` tier

### Why it exists

v0's blanket filesystem prohibition makes six real modules non-conformant by
construction. `juv4uk/wsm-desktop` ships six Free Pascal readers — `hwcheck`,
`classify`, `partition`, `profile`, `preflight`, `install` — that read the host's
sysfs tree, and its `tools/pascal/wasi-capabilities.json` declares exactly
`path_open`, `fd_prestat_get`, `path_filestat_get`, `fd_read`, `fd_close`. They
are not witnesses: a witness replays byte-for-byte from bytes the host composed,
while a collector's input *is* the machine state. Refusing them is correct for
`witness` and useless as a description of what they are, so the profile grows a
tier instead of weakening the tier it already has.

### The five imports it adds

| Import | Verdict | What it lets the module observe |
| :--- | :--- | :--- |
| `path_open` | allowed in `collector`, prohibited in `witness` | Opens a path **inside** a directory the host preopened, read-only. The host, not the module, decides which directory that is. |
| `fd_prestat_get` | allowed in `collector`, prohibited in `witness` | The shape of one preopened descriptor: that it is a preopen, and how long its name is. |
| `fd_prestat_dir_name` | allowed in `collector`, prohibited in `witness` | The name the host gave that preopen — how the module learns what it is allowed to look inside. |
| `path_filestat_get` | allowed in `collector`, prohibited in `witness` | Metadata of a path inside the preopen: size, type, times. Content-free, and enough for a reader to size a buffer. |
| `fd_close` | allowed in `collector`, prohibited in `witness` | Releases a descriptor. Not an observation at all; it is here so a reader can close what it opened instead of exhausting the host's descriptor table. |

`fd_read` completes the set: the six readers declare it too, and it is already
admitted by `witness`.

### `path_open` — allowed in `collector`, with three host duties

Read-only: the host grants `RIGHTS_FD_READ` and nothing that can mutate, and the
rights mask — not the module's good behaviour — is what makes it read-only.
Three duties fall on the host because the import section cannot express them:

1. **Visibility.** Only descriptors the host preopened are reachable. A
   collector gets one directory; absolute paths and `..` traversal out of it are
   refused by the host.
2. **Symlinks.** `path_open` follows a symlink unless the host withholds
   `LOOKUPFLAGS_SYMLINK_FOLLOW`, and a symlink inside the tree may point
   anywhere. The host must not follow symlinks in `collector`. `path_readlink`
   is prohibited, so the module cannot even observe that it met one.
3. **Rights.** The module is never granted write, allocate or filestat-set
   rights on what it opens.

### What stays prohibited in `collector`, and why

- **Every write** — `path_create_directory`, `path_remove_directory`,
  `path_unlink_file`, `fd_pwrite`, `fd_allocate`, `fd_filestat_set_size`,
  `fd_filestat_set_times`, `path_filestat_set_times`, `path_rename`,
  `path_link`, `path_symlink`. A collector reads. A module that can write turns
  the run into a mutation of the host's tree, and the tree hash in the witness
  record would describe the state *before* the module changed it.
- **`fd_seek`** — the read position would become a second input channel that the
  tree hash does not cover: two runs over the same tree could read different
  byte windows and legitimately disagree. A collector reads a path forward and
  closes it.
- **`fd_readdir`** — enumeration is refused, deliberately, for two reasons and
  the second is decisive. First, it observes the *shape* of the tree — which
  entries exist, in what order — rather than the content of a path the module
  named, which is wider than a collector needs: a collector's paths come from its
  input, not from a listing. Second, directory order is not specified by WASI; it
  is whatever the host filesystem returns, so two hosts with byte-identical trees
  could hand over the same entries in different orders and the run would diverge
  even though the tree hash matches. That would break the very comparability rule
  that justifies the tier. A module that needs the layout of the tree should
  receive the layout as input.
- **Networking, threads, `poll_oneoff`, `proc_raise`, `sched_yield`** — unchanged
  from `witness`. A collector must still not reach anything, and a run must still
  be single-entry-point and byte-exact.
- **All of `args_*` and `environ_*`** — ambient authority. In `witness` these are
  deferred; in `collector` they are prohibited, because the deferral argument
  ("a real need may appear once `sens#6354` states its witness inputs") is already
  answered here: the collector's input is the tree, named by the host. Adding the
  host's own argv or environment on top would make a run incomparable even with a
  matching tree hash.
- **`clock_*` and `random_get`** — non-determinism, for the same reason and with
  the same move from deferred to prohibited.

### Determinism is carried by the input, not by the profile

`witness` is deterministic by construction: its only input is the bytes the host
wrote to fd 0, so "same module, same bytes, same output" is a property of the
profile itself. `collector` cannot make that claim — the module reads host state
that is not in the byte stream — so the profile moves the obligation into the
host's record.

**The host must record the hash of the preopened tree as part of the witness**,
and **a `collector` result is comparable only against another run whose tree hash
matches.** Without that pair of facts a collector output is an observation with
no context: nobody can say which machine state produced it, so nobody can replay,
diff or re-derive it. Two runs over different trees are not two results; they are
two different experiments.

What the hash must cover, and what it cannot: it must cover the names and
contents of every file the module could reach through the preopen, taken on the
same view of the tree the module will see (same symlink policy, same mount). It
cannot cover what the module *asks for* — the paths come from the input bytes —
so the witness record needs both, the tree hash and the input bytes. It also
cannot rescue a host that violates the prohibitions above: a clock read or an
entropy read is outside the hash, which is why those imports stay prohibited
rather than merely discouraged.

## 8. What a module must not do

This table is the `witness` tier. `collector` relaxes exactly one row — it
admits read-only filesystem access to one host-preopened tree — and §7 says
which filesystem imports it admits and which it still refuses. Everything else
here holds in both tiers.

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
(§11) and says plainly that the limit is host policy, not module shape.

## 9. How a host verifies conformance before running

Mechanically, from the binary. **A label is not evidence:** a file named
`*.wasi.wasm`, a `package.json` field, a build-system flag or a README claim
proves nothing. The host reads the module's own import section — and the tier is
the host's choice, never the module's claim.

0. **Tier.** Pick the tier before reading anything: `witness` unless the host is
   deliberately exposing a preopened tree, in which case `collector`. The tier
   decides which allowed set step 3 checks against, and it is recorded next to
   the verdict.
1. **Header.** Read the 8-byte preamble: magic `\0asm`, binary version 1. A
   component (layer byte 1) is rejected here — v0 shape is a core module.
2. **Sections.** Walk the section table (id, size, payload) to the import
   section (id 2) and to the export section (id 7). Unknown section ids make the
   module invalid; reject.
3. **Import entries.** For each entry, decode `module`, `name` and the
   descriptor kind:
   - `module` must equal `wasi_snapshot_preview1`. Any other namespace —
     `env`, `wsm`, a vendor name — is refused, whatever the field name is.
   - `name` must be in the allowed set of the selected tier: `fd_write`,
     `fd_read`, `proc_exit` for `witness`; those three plus `fd_close`,
     `fd_prestat_dir_name`, `fd_prestat_get`, `path_filestat_get`, `path_open`
     for `collector`. A `collector`-only name declared to a `witness` host is
     refused, and the refusal names `witness`.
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
   and the tier it was checked against, in declaration order — deterministic, so
   it can be quoted in evidence.
8. **Collector only.** If the tier is `collector`, the host also records the hash
   of the preopened tree in the witness (§7). A result without it is not
   comparable with any other result.

Steps 3, 4 and 5 are the ones that matter, and step 3 is the whole of the
policy. The reference decision function for step 3 is
`wasi::check_module_imports_in(tier, imports)` in this crate: it takes the
already-decoded list of `(module, name)` pairs and returns the first violation,
tagged with the tier. `wasi::check_module_imports` is the same function applied
to `witness` and keeps its v0 meaning. **It deliberately does
not parse WebAssembly bytes** — decoding needs a parser, this package has no
dependencies and the owner's rules forbid adding one for a proposal. So the
division is: the host decodes (§9 steps 1, 2, 6), this crate states the verdict
rule (§9 step 3), and the JSON projection lets a host in another language do
both without reading Lisp.

The same rule is stated three ways — prose here, `wasi-profile.json` for
machines, `check_module_imports_in` for Rust hosts — and a test requires the
prose and the constants to agree, so the three cannot drift apart silently.

## 10. Machine-readable description

Generated from `wsm-os-target/src/wasi.rs`; do not edit by hand. Regenerate with
the commands in §12.

`witness` — allowed imports:

<!-- wasi-profile:witness-allowed-imports -->
fd_read
fd_write
proc_exit
<!-- /wasi-profile:witness-allowed-imports -->

`witness` — deferred imports (named, not admitted):

<!-- wasi-profile:witness-deferred-imports -->
args_get
args_sizes_get
clock_res_get
clock_time_get
environ_get
environ_sizes_get
random_get
<!-- /wasi-profile:witness-deferred-imports -->

`witness` — prohibited imports (enumerated, so the set is exact and diffable):

<!-- wasi-profile:witness-prohibited-imports -->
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
<!-- /wasi-profile:witness-prohibited-imports -->

`collector` — allowed imports (the `witness` three plus five):

<!-- wasi-profile:collector-allowed-imports -->
fd_close
fd_prestat_dir_name
fd_prestat_get
fd_read
fd_write
path_filestat_get
path_open
proc_exit
<!-- /wasi-profile:collector-allowed-imports -->

`collector` — deferred imports (none; the `witness` deferrals are prohibited here):

<!-- wasi-profile:collector-deferred-imports -->

<!-- /wasi-profile:collector-deferred-imports -->

`collector` — prohibited imports (the `witness` set minus five, plus the seven `witness` deferrals):

<!-- wasi-profile:collector-prohibited-imports -->
args_get
args_sizes_get
clock_res_get
clock_time_get
environ_get
environ_sizes_get
fd_advise
fd_allocate
fd_datasync
fd_fdstat_get
fd_fdstat_set_flags
fd_fdstat_set_rights
fd_filestat_get
fd_filestat_set_size
fd_filestat_set_times
fd_pread
fd_pwrite
fd_readdir
fd_renumber
fd_seek
fd_sync
fd_tell
path_create_directory
path_filestat_set_times
path_link
path_readlink
path_remove_directory
path_rename
path_symlink
path_unlink_file
poll_oneoff
proc_raise
random_get
sched_yield
sock_accept
sock_recv
sock_send
sock_shutdown
<!-- /wasi-profile:collector-prohibited-imports -->

Host descriptor policy: readable fds `0`; writable fds `1` and `2`; any other
descriptor is refused by the host. In `collector` the host additionally assigns
the preopen descriptors itself, the module discovers them with `fd_prestat_get`,
symlink following is forbidden, and paths that escape the preopen are refused.
The tier each set belongs to, the determinism carrier of each tier and the
`witness`-record requirement are carried by the same projections
(`tiers`, `default-tier`, `<tier>-determinism`, `witness-record`).

## 11. What stays out of scope in v0, and why

- **The tree hash algorithm.** §7 requires a host to record the hash of the
  preopened tree and says what it must cover; it does not pick a function,
  because a profile that named one would be picking a dependency for every host.
  That is a decision for the hosts that must compare records.
- **The preopen layout.** `collector` admits read access to *one* tree. How many
  preopens a host may expose, and where it mounts them, is host policy — the
  module discovers what exists with `fd_prestat_get`, and nothing in the profile
  promises a second one.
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

## 12. Checks that guard this document

```bash
cargo test --workspace                                  # CI: fmt + all tests
cargo run -p wsm-os-target --example emit_wasi_profile > wasi-profile.lisp
cargo run -p wsm-os-target --example emit_wasi_profile -- --json > wasi-profile.json
bash scripts/check-wasi-profile.sh                      # projections + prose agreement
```

`wsm-os-target/tests/wasi_profile_test.rs` asserts that both committed
projections are byte-identical to what the constants render, that the six marked
regions in this document (three per tier) equal the six constant sets exactly
(in both directions, so adding an import without a justification row fails and
adding a row without an import fails), that every allowed and deferred import of
every tier has exactly one row in §5/§6/§7, that each tier's sets are sorted,
duplicate-free and mutually disjoint, that the `witness` allowed set is a strict
subset of the `collector` allowed set, that both tiers classify the same
universe of names, that a `collector`-only import passes `collector` and fails
`witness` with a tier-naming refusal, that a write import fails both tiers, that
the status is still `proposal-awaiting-owner-ratification`, and that the
conformance rule refuses deferred, prohibited, unknown and foreign-namespace
imports.

## 13. Open questions before ratification

To the **owner**:

1. Does this repository own a WASI import profile at all, or does it stay a
   consumer of each repository's own policy? This document assumes the first.
2. Is `environ_get` refused permanently (as §6 recommends) or deferred like the
   rest?
3. Ratification form: an answer in #39, a new contract version, or a separate
   ratification file? v0 deliberately does not bump `CONTRACT_VERSION`.
4. Is two tiers the right shape, or should `collector` be a separate profile
   file? One file keeps the nesting (`witness` ⊂ `collector`) visible in one
   place; two files make it possible to ratify `witness` alone.
5. `fd_readdir` is prohibited in `collector` (§7) because directory order is not
   specified and enumeration observes more than a named path. If the six
   `wsm-desktop` readers turn out to need enumeration, that is a `collector`
   revision with its own argument, not a silent admission.
6. Must the six `wsm-desktop` readers pass `collector` as written — five imports
   and nothing else — before this tier is ratified? This proposal assumes so and
   claims no such run; it was not executed here.
7. `AGENTS.md` forbids new branches for agents; the proposal arrived on a branch
   and a pull request. Which rule governs — the standing ban, or an exception
   for proposals that must be reviewed before they touch `main`?

To **`cml`**:

8. Is the WASI Preview 1 backend (`cml#700`) a producer only, or must it accept
   third-party modules? (Issue #39, question 1.)
9. Does generated code read argv or the environment? If its entry convention
   passes argc/argv, the profile breaks for `cml` and must say so.
10. Does the emitted module export `memory` and `_start`, or does it use a custom
   entry export?

To **`sens`**:

11. What must a witness produce: stdout bytes, an exit status, or both? Is
   stdin-only input sufficient? (Issue #39, question 2.)
12. In the browser gate (`sens#6354`) there is no WASI host: which JavaScript
   shim provides `wasi_snapshot_preview1`, and will it run the same
   import-section check? The shim, not the profile, is the enforcer there.
13. Do any witnesses need a clock or a seed? If yes, the honest form is a
    host-supplied value as input, and this profile needs a framing decision.

## 14. Ratification

Nothing in this file is ratified. Until the owner answers §13, treat the profile
as a draft that `cml` and `sens` may argue against, quote for comparison, or
reject. The projections carry `(ratified . false)` and the status string above
so that no consumer can read this as a contract by accident.
